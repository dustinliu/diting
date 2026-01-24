# Diting Engineering Design Document

| :--- | :--- |
| **Last Updated** | 2026-01-24 |
| **PRD Reference** | [docs/prd.md](file:///Users/dustinl/src/diting/docs/prd.md) |

## Overview

Diting is an Internet Service monitoring daemon that periodically probes HTTP/HTTPS endpoints and exports metrics via OpenTelemetry Protocol (OTLP). By using OpenTelemetry, the system can integrate with most major observability platforms (Prometheus, Datadog, Grafana, Jaeger, etc.) through a single standard.

## System Architecture

### High-Level Architecture

```mermaid
graph TB
    subgraph "Diting Daemon"
        Config[Config Loader]
        Scheduler[Probe Scheduler]
        Prober[HTTP Prober]
        Meter[OTel Meter Provider]
    end

    subgraph "External"
        Targets[Target Services]
        Collector[OTel Collector]
    end

    subgraph "Backends"
        Prometheus[Prometheus]
        Datadog[Datadog]
        Grafana[Grafana Cloud]
        Other[Other Backends...]
    end

    Config -->|Load config| Scheduler
    Scheduler -->|Schedule probes| Prober
    Prober -->|Probe| Targets
    Prober -->|Record metrics| Meter
    Meter -->|OTLP Export| Collector
    Collector --> Prometheus
    Collector --> Datadog
    Collector --> Grafana
    Collector --> Other
```

### Component Interaction

```mermaid
sequenceDiagram
    participant Main
    participant Config
    participant Scheduler
    participant Prober
    participant Meter
    participant Collector

    Main->>Config: Load TOML config
    Main->>Meter: Initialize OTel MeterProvider
    Main->>Scheduler: Start scheduler with targets

    loop Every probe interval
        Scheduler->>Prober: Spawn probe task
        Prober->>Target: HTTP GET request
        Target-->>Prober: Response (or timeout)
        Prober->>Meter: Record metrics
    end

    Note over Meter,Collector: Periodic OTLP export (configurable interval)
    Meter->>Collector: Push metrics via OTLP/gRPC or OTLP/HTTP
```

## Design Decisions

### Push-based OTLP over Pull-based Prometheus

**Decision**: Use OpenTelemetry Push (OTLP) model for metric export.

**Rationale**:
- **Standardization**: OTLP is the industry standard for telemetry.
- **Simplicity**: The daemon does not need to accept inbound connections or run an HTTP server, simplifying security and network configuration.
- **Flexibility**: Users can use the OTel Collector to route data to any backend without changing Diting's code.

**Alternatives Considered**:
- **Prometheus Scraping (Pull)**: Requires running an HTTP server and managing port exposure. Less flexible for non-Prometheus backends (like Datadog) without an adapter.

### Internal Scheduler

**Decision**: Build an internal async scheduler using Tokio.

**Rationale**:
- **Independence**: Allows the daemon to be self-contained and not rely on system cron or external triggers.
- **Concurrency**: Enables probing thousands of endpoints concurrently without blocking.
- **Precision**: Sub-second timing control (though minimum interval is 1m) and easier state management.

### Extensible Prober Architecture

**Decision**: Define a `Prober` trait to decouple the scheduler from protocol logic.

**Rationale**:
- **Future-proofing**: Allows easy addition of TCP, gRPC, or DNS probes in future versions without rewriting the core loop.

## Components

### Config Loader

**Responsibilities**:
- Parse TOML configuration file.
- Validate configuration values (intervals, URLs).
- Apply default values.

### Probe Scheduler

**Responsibilities**:
- maintain timing for each target.
- Spawn async probe tasks without blocking.
- Handle graceful shutdown.

**Design Considerations**:
- Uses `tokio::time::interval` for each target to ensure independent schedules.

### Prober

**Responsibilities**:
- Execute probes against targets.
- Abstract specific protocol details.

**Key Interfaces**:

```rust
use async_trait::async_trait;
use std::time::Duration;

#[async_trait]
pub trait Prober: Send + Sync {
    /// Execute a probe and return the result
    async fn probe(&self, target: &str, timeout: Duration) -> ProbeResult;

    /// Return the protocol name (for metrics labeling)
    fn protocol_name(&self) -> &'static str;
}
```

### OpenTelemetry Metrics

**Responsibilities**:
- Initialize OTel MeterProvider.
- Define metric instruments.
- Record results from Prober.

## Data Model

### Configuration Schema

These structures define the internal representation of the configuration loaded from the file.

```rust
#[derive(Debug, Deserialize)]
pub struct Config {
    pub otel: OtelConfig,
    pub targets: Vec<TargetConfig>,
}

#[derive(Debug, Deserialize)]
pub struct OtelConfig {
    pub endpoint: Option<String>,      // default: "http://localhost:4317"
    pub protocol: Option<String>,      // "grpc" or "http"
    pub export_interval: Option<String>, // e.g., "1m"
    pub service_name: Option<String>,  // default: "diting"
}

#[derive(Debug, Deserialize)]
pub struct TargetConfig {
    pub name: String,
    pub url: String,
    pub interval: String, // e.g., "5m"
    pub timeout: String,  // e.g., "10s"
}
```

**Duration Format Specification**:
Values for intervals and timeouts are strings with a unit suffix:
- `30s` (30 seconds)
- `5m` (5 minutes)
- `1h` (1 hour)

### Internal Data Structures

**ProbeResult**:
Passed between Prober and Metrics recorder.

```rust
#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub success: bool,
    pub status_code: Option<u16>,
    pub duration_secs: f64,
    pub metadata: Option<ProbeMetadata>,
}

#[derive(Debug, Clone)]
pub enum ProbeMetadata {
    Http {
        response_size: Option<u64>,
        content_type: Option<String>,
    },
    // Future expansion for Tcp, Grpc, etc.
}
```

## External Interfaces

### OpenTelemetry Metrics

The system exports the following metrics via OTLP:

| Metric | Instrument Type | Attributes | Description |
|--------|-----------------|------------|-------------|
| `probe.success` | Gauge | `target`, `protocol` | 1 = success, 0 = failure |
| `probe.http.status_code` | Gauge | `target` | HTTP response status code |
| `probe.duration` | Gauge | `target`, `unit=s` | Probe latency in seconds |

### Configuration File (TOML)

User interface for configuring the daemon.

```toml
[otel]
endpoint = "http://localhost:4317"
protocol = "grpc"

[[targets]]
name = "example-api"
url = "https://api.example.com/health"
interval = "5m"
timeout = "10s"
```

## Non-Functional Requirements

| Requirement | Target | Measurement |
|-------------|--------|-------------|
| **Performance** | Probing 500+ endpoints/min | Load testing in local env |
| **Concurrency** | Non-blocking execution | Code review & Async runtime verification |
| **Reliability** | 24/7 continuous operation | Long-running process test |
| **Extensibility** | New protocols < 1 day dev | Architecture review (Prober trait) |

## Directory Structure

```
diting/
├── Cargo.toml
├── diting.toml.example
├── src/
│   ├── main.rs                  # Entry point
│   ├── config.rs                # Config struct & parsing
│   ├── scheduler.rs             # Scheduler logic
│   ├── prober/
│   │   ├── mod.rs               # Prober trait & Result types
│   │   └── http.rs              # HTTP implementation
│   └── telemetry.rs             # OTel setup & recording
├── tests/
│   ├── config_test.rs
│   └── prober_test.rs
└── docs/
    ├── prd.md
    └── edd.md
```

## Technology Stack

| Category | Technology | Notes |
|----------|------------|-------|
| Language | Rust 1.75+ | Memory safety & Performance |
| Async Runtime | tokio | Industry standard for Rust async |
| HTTP Client | reqwest | High-level HTTP client |
| Telemetry | opentelemetry | Official Rust SDK |
| Config | toml | Format handling |

## Assumptions and Constraints

### Assumptions
- Target services connect via standard HTTP/HTTPS.
- OTel Collector is available if metric export is needed.
- Write permission for logs/output.

### Constraints
- Minimum probe interval: 1 minute.
- No dynamic reload of config (process restart required).
- No built-in alerting (relies on downstream platform).

## Security Considerations

- **TLS**: HTTPS probes verify certificates by default.
- **Permissions**: Daemon requires network access; Config file should be read-only for the daemon user (`chmod 600`).
- **Attack Surface**: No open listening ports (Push model).

## Implementation Order

1.  **Core & Config**: Setup project, implement Config parsing/validation.
2.  **Prober**: Implement `Prober` trait and HTTP logic.
3.  **Scheduling**: Build async scheduler loop.
4.  **Telemetry**: Integrate OpenTelemetry SDK.
5.  **Integration & CLI**: Combine all components, add graceful shutdown.

## References

- [OpenTelemetry Rust](https://github.com/open-telemetry/opentelemetry-rust)
- [Tokio Documentation](https://tokio.rs/)
