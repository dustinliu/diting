//! Configuration module for Diting.
//!
//! This module handles parsing and validation of TOML configuration files.

use serde::Deserialize;
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Main configuration structure.
#[derive(Debug, Clone)]
pub struct Config {
    pub otel: OtelConfig,
    pub targets: Vec<TargetConfig>,
}

/// OpenTelemetry configuration.
#[derive(Debug, Clone)]
pub struct OtelConfig {
    pub endpoint: String,
    pub protocol: OtelProtocol,
    pub export_interval: Duration,
    pub service_name: String,
}

/// OpenTelemetry export protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtelProtocol {
    Grpc,
    Http,
}

/// Target endpoint configuration.
#[derive(Debug, Clone)]
pub struct TargetConfig {
    pub name: String,
    pub url: String,
    pub interval: Duration,
    pub timeout: Duration,
}

/// Configuration parsing error.
#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Parse(toml::de::Error),
    Validation(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "IO error: {}", e),
            ConfigError::Parse(e) => write!(f, "Parse error: {}", e),
            ConfigError::Validation(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(err: std::io::Error) -> Self {
        ConfigError::Io(err)
    }
}

impl From<toml::de::Error> for ConfigError {
    fn from(err: toml::de::Error) -> Self {
        ConfigError::Parse(err)
    }
}

// Raw configuration structures for TOML deserialization
#[derive(Debug, Deserialize)]
struct RawConfig {
    otel: Option<RawOtelConfig>,
    #[serde(default)]
    targets: Vec<RawTargetConfig>,
}

#[derive(Debug, Deserialize)]
struct RawOtelConfig {
    endpoint: Option<String>,
    protocol: Option<String>,
    export_interval: Option<String>,
    service_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawTargetConfig {
    name: String,
    url: String,
    interval: Option<String>,
    timeout: Option<String>,
}

// Default values
const DEFAULT_OTEL_ENDPOINT: &str = "http://localhost:4317";
const DEFAULT_OTEL_PROTOCOL: &str = "grpc";
const DEFAULT_EXPORT_INTERVAL: &str = "1m";
const DEFAULT_SERVICE_NAME: &str = "diting";
const DEFAULT_PROBE_INTERVAL: &str = "5m";
const DEFAULT_PROBE_TIMEOUT: &str = "10s";
const MIN_PROBE_INTERVAL_SECS: u64 = 60; // 1 minute

impl Config {
    /// Load configuration from a TOML file.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path)?;
        Self::parse(&content)
    }

    /// Parse configuration from a TOML string.
    pub fn parse(content: &str) -> Result<Self, ConfigError> {
        let raw: RawConfig = toml::from_str(content)?;
        Self::from_raw(raw)
    }

    fn from_raw(raw: RawConfig) -> Result<Self, ConfigError> {
        let otel = Self::parse_otel_config(raw.otel)?;
        let targets = raw
            .targets
            .into_iter()
            .map(Self::parse_target_config)
            .collect::<Result<Vec<_>, _>>()?;

        if targets.is_empty() {
            return Err(ConfigError::Validation(
                "At least one target must be configured".to_string(),
            ));
        }

        Ok(Config { otel, targets })
    }

    fn parse_otel_config(raw: Option<RawOtelConfig>) -> Result<OtelConfig, ConfigError> {
        let raw = raw.unwrap_or(RawOtelConfig {
            endpoint: None,
            protocol: None,
            export_interval: None,
            service_name: None,
        });

        let endpoint = raw
            .endpoint
            .unwrap_or_else(|| DEFAULT_OTEL_ENDPOINT.to_string());

        let protocol = match raw
            .protocol
            .as_deref()
            .unwrap_or(DEFAULT_OTEL_PROTOCOL)
            .to_lowercase()
            .as_str()
        {
            "grpc" => OtelProtocol::Grpc,
            "http" => OtelProtocol::Http,
            other => {
                return Err(ConfigError::Validation(format!(
                    "Invalid protocol '{}', expected 'grpc' or 'http'",
                    other
                )));
            }
        };

        let export_interval = parse_duration(
            raw.export_interval
                .as_deref()
                .unwrap_or(DEFAULT_EXPORT_INTERVAL),
        )?;

        let service_name = raw
            .service_name
            .unwrap_or_else(|| DEFAULT_SERVICE_NAME.to_string());

        Ok(OtelConfig {
            endpoint,
            protocol,
            export_interval,
            service_name,
        })
    }

    fn parse_target_config(raw: RawTargetConfig) -> Result<TargetConfig, ConfigError> {
        // Validate URL format
        if !raw.url.starts_with("http://") && !raw.url.starts_with("https://") {
            return Err(ConfigError::Validation(format!(
                "Invalid URL '{}': must start with http:// or https://",
                raw.url
            )));
        }

        let interval = parse_duration(raw.interval.as_deref().unwrap_or(DEFAULT_PROBE_INTERVAL))?;

        // Validate minimum interval
        if interval.as_secs() < MIN_PROBE_INTERVAL_SECS {
            return Err(ConfigError::Validation(format!(
                "Interval for target '{}' is {}s, minimum allowed is {}s",
                raw.name,
                interval.as_secs(),
                MIN_PROBE_INTERVAL_SECS
            )));
        }

        let timeout = parse_duration(raw.timeout.as_deref().unwrap_or(DEFAULT_PROBE_TIMEOUT))?;

        Ok(TargetConfig {
            name: raw.name,
            url: raw.url,
            interval,
            timeout,
        })
    }
}

/// Parse a duration string (e.g., "30s", "5m", "1h") into a Duration.
fn parse_duration(s: &str) -> Result<Duration, ConfigError> {
    humantime::parse_duration(s.trim())
        .map_err(|e| ConfigError::Validation(format!("Invalid duration '{}': {}", s, e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_duration() {
        // Basic formats
        assert_eq!(parse_duration("30s").unwrap(), Duration::from_secs(30));
        assert_eq!(parse_duration("5m").unwrap(), Duration::from_secs(300));
        assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));
        // Combined format (humantime feature)
        assert_eq!(parse_duration("1m 30s").unwrap(), Duration::from_secs(90));
        // Invalid formats
        assert!(parse_duration("").is_err());
        assert!(parse_duration("abc").is_err());
    }

    #[test]
    fn test_parse_minimal_config() {
        let config_str = r#"
[[targets]]
name = "test"
url = "https://example.com/health"
"#;
        let config = Config::parse(config_str).unwrap();
        assert_eq!(config.targets.len(), 1);
        assert_eq!(config.targets[0].name, "test");
        assert_eq!(config.targets[0].url, "https://example.com/health");
        assert_eq!(config.targets[0].interval, Duration::from_secs(300)); // default 5m
        assert_eq!(config.targets[0].timeout, Duration::from_secs(10)); // default 10s
    }

    #[test]
    fn test_parse_full_config() {
        let config_str = r#"
[otel]
endpoint = "http://collector:4317"
protocol = "grpc"
export_interval = "30s"
service_name = "my-diting"

[[targets]]
name = "api"
url = "https://api.example.com/health"
interval = "1m"
timeout = "5s"

[[targets]]
name = "web"
url = "https://www.example.com"
interval = "2m"
timeout = "15s"
"#;
        let config = Config::parse(config_str).unwrap();

        // Check OTel config
        assert_eq!(config.otel.endpoint, "http://collector:4317");
        assert_eq!(config.otel.protocol, OtelProtocol::Grpc);
        assert_eq!(config.otel.export_interval, Duration::from_secs(30));
        assert_eq!(config.otel.service_name, "my-diting");

        // Check targets
        assert_eq!(config.targets.len(), 2);
        assert_eq!(config.targets[0].name, "api");
        assert_eq!(config.targets[0].interval, Duration::from_secs(60));
        assert_eq!(config.targets[1].name, "web");
        assert_eq!(config.targets[1].interval, Duration::from_secs(120));
    }

    #[test]
    fn test_parse_default_otel_config() {
        let config_str = r#"
[[targets]]
name = "test"
url = "https://example.com"
"#;
        let config = Config::parse(config_str).unwrap();
        assert_eq!(config.otel.endpoint, DEFAULT_OTEL_ENDPOINT);
        assert_eq!(config.otel.protocol, OtelProtocol::Grpc);
        assert_eq!(config.otel.service_name, DEFAULT_SERVICE_NAME);
    }

    #[test]
    fn test_invalid_url() {
        let config_str = r#"
[[targets]]
name = "bad"
url = "ftp://example.com"
"#;
        let result = Config::parse(config_str);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Invalid URL"));
    }

    #[test]
    fn test_interval_below_minimum() {
        let config_str = r#"
[[targets]]
name = "fast"
url = "https://example.com"
interval = "30s"
"#;
        let result = Config::parse(config_str);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("minimum"));
    }

    #[test]
    fn test_empty_targets() {
        let config_str = r#"
[otel]
endpoint = "http://localhost:4317"
"#;
        let result = Config::parse(config_str);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("At least one target"));
    }

    #[test]
    fn test_invalid_protocol() {
        let config_str = r#"
[otel]
protocol = "websocket"

[[targets]]
name = "test"
url = "https://example.com"
"#;
        let result = Config::parse(config_str);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Invalid protocol"));
    }

    #[test]
    fn test_http_protocol() {
        let config_str = r#"
[otel]
protocol = "http"

[[targets]]
name = "test"
url = "https://example.com"
"#;
        let config = Config::parse(config_str).unwrap();
        assert_eq!(config.otel.protocol, OtelProtocol::Http);
    }
}
