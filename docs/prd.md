# Diting (諦聽) PRD

| :--- | :--- |
| **Last Updated** | 2026-01-24 |

## Goal

Build an Internet Service monitoring system that can periodically probe the
availability and performance of multiple Internet Services, collect metrics, and
send them to an Observability Platform. This allows users to track service
health using existing monitoring tools.

**Success Metrics:**
- Consistently probe all configured services at the specified intervals.
- Correctlly collect and output Status Code and Latency metrics.
- Successfully integrate with at least one major Observability Platform.

## Target Audience

- **SRE / DevOps Engineers**: Operations personnel who need to monitor the
  availability of multiple Internet Services.
- **Platform Engineers**: Engineers who need to integrate monitoring data into
  an existing Observability Stack.

## Functional Requirements

- **[FR-001] Service Endpoint Probing**
  - **Priority**: High
  - **Description**: The system must be able to connect to configured Service
    Endpoints and perform health checks.
  - **Rationale**: This is the core functionality of the monitoring system and
    must actively probe target services.
  - **Acceptance Criteria**:
    - Support HTTP endpoint probing.
    - Support HTTPS endpoint probing.
    - Able to handle connection timeouts.
    - Able to handle DNS resolution failures.

- **[FR-002] Metrics Collection**
  - **Priority**: High
  - **Description**: Collect Status Code and Latency information for each probe.
  - **Rationale**: These metrics are key indicators for measuring service
    health.
  - **Acceptance Criteria**:
    - Record HTTP Response Status Code.
    - Record request latency (Latency).
    - When a probe fails (e.g., timeout, connection refused), relevant metrics
      must still be recorded (e.g., marked as a failed state).

- **[FR-003] Export Metrics to Observability Platform**
  - **Priority**: High
  - **Description**: Send collected metrics to an Observability Platform.
  - **Rationale**: Allow users to view data and set alerts through existing
    monitoring tools.
  - **Acceptance Criteria**:
    - Use an extensible architecture to support various Observability Platforms.
    - Initially support at least one major platform (e.g., Prometheus,
      Datadog, etc.).
    - Metrics format must comply with the target platform's standards.

- **[FR-004] Probing Interval Configuration**
  - **Priority**: High
  - **Description**: Users can configure the probing interval via a Config File.
  - **Rationale**: Different services may require different probing frequencies.
  - **Acceptance Criteria**:
    - Default probing interval is 5 minutes.
    - Minimum probing interval must not be less than 5 minutes.
    - Users can individually configure intervals for each Service.
    - If the interval setting is invalid, the system should use the default
      value and log a warning.

- **[FR-005] Config File Management**
  - **Priority**: High
  - **Description**: The system loads monitoring targets and settings via a
    Config File.
  - **Rationale**: Allow users to easily manage monitoring objects.
  - **Acceptance Criteria**:
    - Config File format must be human-readable.
    - Config File must support comments.
    - Able to configure multiple Service Endpoints.
    - Able to configure Observability Platform related settings.

- **[FR-006] Daemon Process Execution**
  - **Priority**: High
  - **Description**: The system runs as an independent daemon process.
  - **Rationale**: Ensure continuous monitoring without manual intervention.
  - **Acceptance Criteria**:
    - The process can run continuously in the background.
    - Support graceful shutdown.
    - The process can be restarted by system service management tools if it
      terminates unexpectedly.

## Non-Functional Requirements

- **Performance**:
  - A single probe should not block the execution of other probing tasks.
  - The system must be capable of probing at least 500 Endpoints within one
    minute.
- **Reliability**: The stability of the system itself should not affect the
  target services.
- **Extensibility**:
  - The architectural design should reserve space for expansion to support other
    protocols like TCP and gRPC in the future.
  - The architectural design should support adding new Observability Platform
    integrations.
- **Operability**: The system should output sufficient logs for troubleshooting.

## Scope & Constraints

### In Scope
- HTTP/HTTPS endpoint probing.
- Status Code and Latency metrics collection.
- Config File management.
- Observability Platform integration (at least one).
- Daemon process mode execution.

### Out of Scope
- TCP/UDP port probing (future versions).
- gRPC, WebSocket, and other protocol probing (future versions).
- Alert notification functionality within the system itself (handled by the
  Observability Platform).
- Web UI management interface.
- Dynamic adding/removing of monitoring targets (requires config reload).

### Future Considerations
- Support TCP port connectivity probing.
- Support more protocols (gRPC, WebSocket, etc.).
- Support dynamic Config File reloading (hot reload).
- Support endpoint probing with mTLS authentication.

## UI/UX Design

This system is a CLI daemon process with no UI. Users interact via:
1. Editing the Config File to configure monitoring targets.
2. Viewing metrics and setting alerts through the Observability Platform's UI.

## Analytics & Metrics

Metrics generated by the system:
- `probe_success`: Whether the probe was successful (1 = Success, 0 = Failure).
- `probe_http_status_code`: HTTP Response Status Code.
- `probe_duration_seconds`: Probe latency (seconds).

## Questions & Open Items

- *(Resolved)* Config File format: Decided by the Software Engineer; must be
  human-readable and support comments.
- *(Resolved)* Probe failure handling: Simply collect metrics and let the
  Observability Platform handle alerts.
