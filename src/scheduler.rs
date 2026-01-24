//! Scheduler module - manages periodic probe execution.

use crate::config::TargetConfig;
use crate::prober::{ProbeResult, Prober};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::interval;
use tracing::{error, info};

/// Probe result with target information.
#[derive(Debug)]
pub struct ProbeEvent {
    /// Target name.
    pub target_name: String,
    /// Target URL.
    #[allow(dead_code)] // Reserved for extended metrics labels
    pub target_url: String,
    /// Probe result.
    pub result: ProbeResult,
}

/// Scheduler for managing probe execution.
pub struct Scheduler<P: Prober> {
    prober: Arc<P>,
    targets: Vec<TargetConfig>,
    result_sender: mpsc::Sender<ProbeEvent>,
}

impl<P: Prober + 'static> Scheduler<P> {
    /// Create a new scheduler.
    pub fn new(
        prober: P,
        targets: Vec<TargetConfig>,
        result_sender: mpsc::Sender<ProbeEvent>,
    ) -> Self {
        Self {
            prober: Arc::new(prober),
            targets,
            result_sender,
        }
    }

    /// Run the scheduler until shutdown signal is received.
    ///
    /// This spawns a separate task for each target with its own interval.
    pub async fn run(self, mut shutdown: mpsc::Receiver<()>) {
        let mut handles = Vec::new();

        // Spawn a task for each target
        for target in self.targets {
            let prober = Arc::clone(&self.prober);
            let sender = self.result_sender.clone();
            let target_name = target.name.clone();
            let target_url = target.url.clone();
            let probe_interval = target.interval;
            let probe_timeout = target.timeout;

            let handle = tokio::spawn(async move {
                let mut interval_timer = interval(probe_interval);

                loop {
                    // Wait for the next tick
                    interval_timer.tick().await;

                    info!(target = %target_name, url = %target_url, "Starting probe");

                    // Execute the probe
                    let result = prober.probe(&target_url, probe_timeout).await;

                    info!(
                        target = %target_name,
                        success = result.success,
                        status_code = ?result.status_code,
                        duration_secs = result.duration_secs,
                        "Probe completed"
                    );

                    // Send the result
                    let event = ProbeEvent {
                        target_name: target_name.clone(),
                        target_url: target_url.clone(),
                        result,
                    };

                    if let Err(e) = sender.send(event).await {
                        error!("Failed to send probe result: {}", e);
                    }
                }
            });

            handles.push(handle);
        }

        // Wait for shutdown signal
        shutdown.recv().await;

        info!("Shutdown signal received, stopping scheduler");

        // Abort all probe tasks
        for handle in handles {
            handle.abort();
        }
    }
}

/// Start the scheduler and return a sender for probe results and a shutdown trigger.
pub fn start_scheduler<P: Prober + 'static>(
    prober: P,
    targets: Vec<TargetConfig>,
) -> (mpsc::Receiver<ProbeEvent>, mpsc::Sender<()>) {
    let (result_sender, result_receiver) = mpsc::channel::<ProbeEvent>(100);
    let (shutdown_sender, shutdown_receiver) = mpsc::channel::<()>(1);

    let scheduler = Scheduler::new(prober, targets, result_sender);

    tokio::spawn(async move {
        scheduler.run(shutdown_receiver).await;
    });

    (result_receiver, shutdown_sender)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prober::ProbeResult;
    use async_trait::async_trait;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    /// Mock prober for testing.
    struct MockProber {
        call_count: Arc<AtomicUsize>,
    }

    impl MockProber {
        fn new() -> Self {
            Self {
                call_count: Arc::new(AtomicUsize::new(0)),
            }
        }

        fn call_count(&self) -> usize {
            self.call_count.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl Prober for MockProber {
        async fn probe(&self, _target: &str, _timeout: Duration) -> ProbeResult {
            self.call_count.fetch_add(1, Ordering::SeqCst);
            ProbeResult::success(200, 0.1, None)
        }

        fn protocol_name(&self) -> &'static str {
            "mock"
        }
    }

    #[tokio::test]
    async fn test_scheduler_creation() {
        let prober = MockProber::new();
        let targets = vec![TargetConfig {
            name: "test".to_string(),
            url: "https://example.com".to_string(),
            interval: Duration::from_secs(60),
            timeout: Duration::from_secs(10),
        }];

        let (sender, _receiver) = mpsc::channel(10);
        let scheduler = Scheduler::new(prober, targets, sender);

        assert_eq!(scheduler.targets.len(), 1);
    }

    #[tokio::test]
    async fn test_start_scheduler() {
        let prober = MockProber::new();
        let targets = vec![TargetConfig {
            name: "test".to_string(),
            url: "https://example.com".to_string(),
            interval: Duration::from_millis(100), // Short interval for testing
            timeout: Duration::from_secs(10),
        }];

        let (mut result_receiver, shutdown_sender) = start_scheduler(prober, targets);

        // Wait for at least one probe result
        let result = tokio::time::timeout(Duration::from_secs(1), result_receiver.recv()).await;

        assert!(result.is_ok());
        let event = result.unwrap().unwrap();
        assert_eq!(event.target_name, "test");
        assert!(event.result.success);

        // Shutdown
        let _ = shutdown_sender.send(()).await;
    }

    #[tokio::test]
    async fn test_probe_event_fields() {
        let result = ProbeResult::success(200, 0.5, None);
        let event = ProbeEvent {
            target_name: "api".to_string(),
            target_url: "https://api.example.com".to_string(),
            result,
        };

        assert_eq!(event.target_name, "api");
        assert_eq!(event.target_url, "https://api.example.com");
        assert!(event.result.success);
        assert_eq!(event.result.status_code, Some(200));
    }
}
