//! Prober module - defines the Prober trait and common types.

pub mod http;

use async_trait::async_trait;
use std::time::Duration;

/// Result of a probe operation.
#[derive(Debug, Clone)]
pub struct ProbeResult {
    /// Whether the probe was successful.
    /// True if the server responded (regardless of status code).
    /// False only if network error or timeout occurred.
    pub success: bool,

    /// HTTP status code (if available).
    pub status_code: Option<u16>,

    /// Probe duration in seconds.
    pub duration_secs: f64,

    /// Additional metadata about the probe.
    #[allow(dead_code)] // Reserved for future use (e.g., extended metrics)
    pub metadata: Option<ProbeMetadata>,
}

/// Protocol-specific metadata.
#[allow(dead_code)] // Reserved for future protocol extensions
#[derive(Debug, Clone)]
pub enum ProbeMetadata {
    /// HTTP-specific metadata.
    Http {
        /// Response body size in bytes (if available).
        response_size: Option<u64>,
        /// Content-Type header value (if available).
        content_type: Option<String>,
    },
}

/// Trait for implementing different probe protocols.
#[async_trait]
pub trait Prober: Send + Sync {
    /// Execute a probe against the target URL with the specified timeout.
    async fn probe(&self, target: &str, timeout: Duration) -> ProbeResult;

    /// Return the protocol name (used for metrics labeling).
    #[allow(dead_code)] // Reserved for multi-protocol metrics differentiation
    fn protocol_name(&self) -> &'static str;
}

impl ProbeResult {
    /// Create a successful probe result.
    pub fn success(status_code: u16, duration_secs: f64, metadata: Option<ProbeMetadata>) -> Self {
        Self {
            success: true,
            status_code: Some(status_code),
            duration_secs,
            metadata,
        }
    }

    /// Create a failed probe result (network error or timeout).
    pub fn failure(duration_secs: f64) -> Self {
        Self {
            success: false,
            status_code: None,
            duration_secs,
            metadata: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_probe_result_success() {
        let result = ProbeResult::success(200, 0.5, None);
        assert!(result.success);
        assert_eq!(result.status_code, Some(200));
        assert_eq!(result.duration_secs, 0.5);
    }

    #[test]
    fn test_probe_result_failure() {
        let result = ProbeResult::failure(10.0);
        assert!(!result.success);
        assert_eq!(result.status_code, None);
        assert_eq!(result.duration_secs, 10.0);
    }

    #[test]
    fn test_probe_result_with_metadata() {
        let metadata = ProbeMetadata::Http {
            response_size: Some(1024),
            content_type: Some("application/json".to_string()),
        };
        let result = ProbeResult::success(200, 0.3, Some(metadata));

        assert!(result.success);
        if let Some(ProbeMetadata::Http {
            response_size,
            content_type,
        }) = result.metadata
        {
            assert_eq!(response_size, Some(1024));
            assert_eq!(content_type, Some("application/json".to_string()));
        } else {
            panic!("Expected Http metadata");
        }
    }
}
