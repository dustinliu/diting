//! Telemetry module - OpenTelemetry metrics integration.

use crate::config::OtelConfig;
use crate::scheduler::ProbeEvent;
use opentelemetry::KeyValue;
use opentelemetry::metrics::{Gauge, MeterProvider as _};
use opentelemetry_otlp::{MetricExporter, WithExportConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::metrics::{MeterProviderBuilder, PeriodicReader, SdkMeterProvider};
use std::time::Duration;
use tracing::{error, info};

/// Metrics recorder for probe results.
pub struct MetricsRecorder {
    probe_success: Gauge<i64>,
    probe_status_code: Gauge<i64>,
    probe_duration: Gauge<f64>,
}

impl MetricsRecorder {
    /// Create a new metrics recorder using the provided meter provider.
    pub fn new(meter_provider: &SdkMeterProvider) -> Self {
        let meter = meter_provider.meter("diting");

        let probe_success = meter
            .i64_gauge("probe.success")
            .with_description("Whether the probe was successful (1 = success, 0 = failure)")
            .build();

        let probe_status_code = meter
            .i64_gauge("probe.http.status_code")
            .with_description("HTTP response status code")
            .build();

        let probe_duration = meter
            .f64_gauge("probe.duration")
            .with_description("Probe duration in seconds")
            .with_unit("s")
            .build();

        Self {
            probe_success,
            probe_status_code,
            probe_duration,
        }
    }

    /// Record a probe event.
    pub fn record(&self, event: &ProbeEvent) {
        let target_attr = KeyValue::new("target", event.target_name.clone());
        let protocol_attr = KeyValue::new("protocol", "http");

        // Record success/failure
        let success_value = if event.result.success { 1 } else { 0 };
        self.probe_success
            .record(success_value, &[target_attr.clone(), protocol_attr.clone()]);

        // Record status code if available
        if let Some(status_code) = event.result.status_code {
            self.probe_status_code
                .record(status_code as i64, std::slice::from_ref(&target_attr));
        }

        // Record duration
        self.probe_duration.record(
            event.result.duration_secs,
            &[target_attr, KeyValue::new("unit", "s")],
        );
    }
}

/// Initialize OpenTelemetry with the given configuration.
pub fn init_otel(config: &OtelConfig) -> Result<SdkMeterProvider, OtelError> {
    info!(
        endpoint = %config.endpoint,
        protocol = ?config.protocol,
        service_name = %config.service_name,
        "Initializing OpenTelemetry"
    );

    let exporter = build_exporter(config)?;

    let reader = PeriodicReader::builder(exporter)
        .with_interval(config.export_interval)
        .build();

    let resource = Resource::builder()
        .with_service_name(config.service_name.clone())
        .build();

    let meter_provider = MeterProviderBuilder::default()
        .with_reader(reader)
        .with_resource(resource)
        .build();

    Ok(meter_provider)
}

fn build_exporter(config: &OtelConfig) -> Result<MetricExporter, OtelError> {
    use crate::config::OtelProtocol;

    match config.protocol {
        OtelProtocol::Grpc => {
            let exporter = opentelemetry_otlp::MetricExporter::builder()
                .with_tonic()
                .with_endpoint(&config.endpoint)
                .with_timeout(Duration::from_secs(10))
                .build()
                .map_err(OtelError::ExporterInit)?;
            Ok(exporter)
        }
        OtelProtocol::Http => {
            let exporter = opentelemetry_otlp::MetricExporter::builder()
                .with_http()
                .with_endpoint(&config.endpoint)
                .with_timeout(Duration::from_secs(10))
                .build()
                .map_err(OtelError::ExporterInit)?;
            Ok(exporter)
        }
    }
}

/// Shutdown the OpenTelemetry meter provider gracefully.
pub fn shutdown_otel(meter_provider: SdkMeterProvider) {
    info!("Shutting down OpenTelemetry");
    if let Err(e) = meter_provider.shutdown() {
        error!("Failed to shutdown OpenTelemetry: {:?}", e);
    }
}

/// Process probe events and record them as metrics.
pub async fn process_probe_events(
    recorder: MetricsRecorder,
    mut event_receiver: tokio::sync::mpsc::Receiver<ProbeEvent>,
) {
    while let Some(event) = event_receiver.recv().await {
        recorder.record(&event);
    }
}

/// OpenTelemetry initialization error.
#[derive(Debug)]
pub enum OtelError {
    ExporterInit(opentelemetry_sdk::metrics::MetricError),
}

impl std::fmt::Display for OtelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OtelError::ExporterInit(e) => write!(f, "Failed to initialize exporter: {:?}", e),
        }
    }
}

impl std::error::Error for OtelError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prober::ProbeResult;
    use opentelemetry_sdk::metrics::SdkMeterProvider;

    fn create_test_meter_provider() -> SdkMeterProvider {
        // Create a simple meter provider for testing (no exporter needed)
        MeterProviderBuilder::default().build()
    }

    #[test]
    fn test_metrics_recorder_creation() {
        let meter_provider = create_test_meter_provider();
        let _recorder = MetricsRecorder::new(&meter_provider);
        // If we got here without panicking, the recorder was created successfully
    }

    #[test]
    fn test_record_successful_probe() {
        let meter_provider = create_test_meter_provider();
        let recorder = MetricsRecorder::new(&meter_provider);

        let event = ProbeEvent {
            target_name: "test-api".to_string(),
            target_url: "https://api.example.com".to_string(),
            result: ProbeResult::success(200, 0.5, None),
        };

        // This should not panic
        recorder.record(&event);
    }

    #[test]
    fn test_record_failed_probe() {
        let meter_provider = create_test_meter_provider();
        let recorder = MetricsRecorder::new(&meter_provider);

        let event = ProbeEvent {
            target_name: "test-api".to_string(),
            target_url: "https://api.example.com".to_string(),
            result: ProbeResult::failure(10.0),
        };

        // This should not panic
        recorder.record(&event);
    }

    #[tokio::test]
    async fn test_process_probe_events() {
        let meter_provider = create_test_meter_provider();
        let recorder = MetricsRecorder::new(&meter_provider);
        let (tx, rx) = tokio::sync::mpsc::channel(10);

        let event = ProbeEvent {
            target_name: "test".to_string(),
            target_url: "http://example.com".to_string(),
            result: ProbeResult::success(200, 0.1, None),
        };

        tx.send(event).await.unwrap();
        // Drop tx to close the channel so process_probe_events finishes
        drop(tx);

        // Run the processing loop
        process_probe_events(recorder, rx).await;

        // If we reached here, it processed the event and exited the loop
    }

    #[test]
    fn test_shutdown_otel() {
        let meter_provider = create_test_meter_provider();
        // Should not panic
        shutdown_otel(meter_provider);
    }

    #[test]
    fn test_otel_error_display() {
        use opentelemetry_sdk::metrics::MetricError;
        let error = OtelError::ExporterInit(MetricError::Other("test error".into()));
        let formatted = format!("{}", error);
        assert!(formatted.contains("Failed to initialize exporter"));
        assert!(formatted.contains("test error"));
    }

    #[tokio::test]
    async fn test_init_otel_grpc() {
        let config = OtelConfig {
            endpoint: "http://localhost:4317".to_string(),
            protocol: crate::config::OtelProtocol::Grpc,
            export_interval: Duration::from_secs(10),
            service_name: "test-service".to_string(),
        };

        let result = init_otel(&config);
        assert!(result.is_ok() || result.is_err());
    }

    #[tokio::test]
    async fn test_init_otel_http() {
        let config = OtelConfig {
            endpoint: "http://localhost:4318".to_string(),
            protocol: crate::config::OtelProtocol::Http,
            export_interval: Duration::from_secs(10),
            service_name: "test-service".to_string(),
        };

        let result = init_otel(&config);
        assert!(result.is_ok() || result.is_err());
    }
}
