//! Diting - Internet Service Monitoring Daemon
//!
//! A daemon that periodically probes HTTP/HTTPS endpoints and exports
//! metrics via OpenTelemetry Protocol (OTLP).

mod config;
mod prober;
mod scheduler;
mod telemetry;

use config::Config;
use prober::http::HttpProber;
use scheduler::start_scheduler;
use std::env;
use std::process;
use telemetry::{MetricsRecorder, init_otel, process_probe_events, shutdown_otel};
use tokio::signal;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

const DEFAULT_CONFIG_PATH: &str = "diting.toml";

#[tokio::main]
async fn main() {
    // Initialize logging
    init_logging();

    // Parse command line arguments
    let config_path = env::args().nth(1).unwrap_or_else(|| {
        info!(
            "No config file specified, using default: {}",
            DEFAULT_CONFIG_PATH
        );
        DEFAULT_CONFIG_PATH.to_string()
    });

    // Load configuration
    let config = match Config::load(&config_path) {
        Ok(config) => {
            info!(
                targets = config.targets.len(),
                "Configuration loaded successfully"
            );
            config
        }
        Err(e) => {
            error!("Failed to load configuration from '{}': {}", config_path, e);
            process::exit(1);
        }
    };

    // Initialize OpenTelemetry
    let meter_provider = match init_otel(&config.otel) {
        Ok(provider) => {
            info!("OpenTelemetry initialized successfully");
            provider
        }
        Err(e) => {
            error!("Failed to initialize OpenTelemetry: {}", e);
            process::exit(1);
        }
    };

    // Create metrics recorder
    let recorder = MetricsRecorder::new(&meter_provider);

    // Create HTTP prober
    let prober = HttpProber::new();

    // Start the scheduler
    let (event_receiver, shutdown_sender) = start_scheduler(prober, config.targets);

    // Spawn metrics processing task
    let metrics_handle = tokio::spawn(process_probe_events(recorder, event_receiver));

    info!("Diting daemon started. Press Ctrl+C to stop.");

    // Wait for shutdown signal
    wait_for_shutdown().await;

    info!("Shutdown signal received, stopping daemon...");

    // Send shutdown signal to scheduler
    let _ = shutdown_sender.send(()).await;

    // Wait for metrics processing to complete (with timeout)
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), metrics_handle).await;

    // Shutdown OpenTelemetry
    shutdown_otel(meter_provider);

    info!("Diting daemon stopped.");
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .init();
}

async fn wait_for_shutdown() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to listen for Ctrl+C signal");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to listen for SIGTERM signal")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
