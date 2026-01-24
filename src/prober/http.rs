//! HTTP/HTTPS Prober implementation.

use super::{ProbeMetadata, ProbeResult, Prober};
use async_trait::async_trait;
use reqwest::Client;
use std::time::{Duration, Instant};

/// HTTP/HTTPS prober implementation using reqwest.
pub struct HttpProber {
    client: Client,
}

impl HttpProber {
    /// Create a new HTTP prober with default settings.
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("diting/0.1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    /// Create a new HTTP prober with a custom client.
    #[allow(dead_code)] // Reserved for custom client configuration
    pub fn with_client(client: Client) -> Self {
        Self { client }
    }
}

impl Default for HttpProber {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Prober for HttpProber {
    async fn probe(&self, target: &str, timeout: Duration) -> ProbeResult {
        let start = Instant::now();

        let result = self.client.get(target).timeout(timeout).send().await;

        let duration_secs = start.elapsed().as_secs_f64();

        match result {
            Ok(response) => {
                let status_code = response.status().as_u16();
                let content_type = response
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string());

                // Try to get content length from header, otherwise get body size
                let response_size = response.content_length();

                let metadata = ProbeMetadata::Http {
                    response_size,
                    content_type,
                };

                ProbeResult::success(status_code, duration_secs, Some(metadata))
            }
            Err(_) => {
                // Network error or timeout - connection failed
                ProbeResult::failure(duration_secs)
            }
        }
    }

    fn protocol_name(&self) -> &'static str {
        "http"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn test_http_prober_creation() {
        let prober = HttpProber::new();
        assert_eq!(prober.protocol_name(), "http");
    }

    #[test]
    fn test_http_prober_default() {
        let prober = HttpProber::default();
        assert_eq!(prober.protocol_name(), "http");
    }

    #[tokio::test]
    async fn test_probe_success_200() {
        let mock_server = MockServer::start().await;
        let prober = HttpProber::new();

        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&mock_server)
            .await;

        let target = format!("{}/health", mock_server.uri());
        let result = prober.probe(&target, Duration::from_secs(1)).await;

        assert!(result.success);
        assert_eq!(result.status_code, Some(200));
        assert!(result.duration_secs >= 0.0);
    }

    #[tokio::test]
    async fn test_probe_failure_404() {
        let mock_server = MockServer::start().await;
        let prober = HttpProber::new();

        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&mock_server)
            .await;

        let target = format!("{}/health", mock_server.uri());
        let result = prober.probe(&target, Duration::from_secs(1)).await;

        // In Diting, we consider 404 as a "successful probe" in terms of "network connectivity",
        // but the status code indicates the application state.
        // Wait, looking at the implementation:
        // Ok(response) => ProbeResult::success(...)
        // So even 404 is "success" = true (meaning probe completed), with status_code = 404.
        assert!(result.success);
        assert_eq!(result.status_code, Some(404));
    }

    #[tokio::test]
    async fn test_probe_failure_500() {
        let mock_server = MockServer::start().await;
        let prober = HttpProber::new();

        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        let target = format!("{}/health", mock_server.uri());
        let result = prober.probe(&target, Duration::from_secs(1)).await;

        assert!(result.success);
        assert_eq!(result.status_code, Some(500));
    }

    #[tokio::test]
    async fn test_probe_timeout() {
        let mock_server = MockServer::start().await;
        let prober = HttpProber::new();

        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(2)))
            .mount(&mock_server)
            .await;

        let target = format!("{}/health", mock_server.uri());
        // Timeout is 1s, delay is 2s
        let result = prober.probe(&target, Duration::from_secs(1)).await;

        assert!(!result.success);
        assert_eq!(result.status_code, None);
    }

    #[tokio::test]
    async fn test_probe_connection_refused() {
        let prober = HttpProber::new();

        // Use a random port on localhost that is likely not listening
        let target = "http://localhost:12345/health";
        let result = prober.probe(target, Duration::from_secs(1)).await;

        assert!(!result.success);
        assert_eq!(result.status_code, None);
    }
}
