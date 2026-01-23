# Diting (諦聽) PRD

## Document Information
- **Last Updated**: 2026-01-23
- **Version**: 1.6
- **Status**: Draft
- **Project Type**: Personal Open Source Project (Public GitHub Repository)
- **Owner**: Personal Project

## Executive Summary
This document outlines the requirements for Diting, an open source network service monitoring system. The system will actively probe web services and other network endpoints, collect metrics (such as latency and HTTP status codes), and forward them to various Observability Platforms. This is a personal learning project with the primary goals of creating a simple, maintainable monitoring solution with clear component responsibilities, straightforward configuration management, and building hands-on experience with distributed systems and observability tools. The project will be publicly available on GitHub for community use and contributions.

## Background & Context

### Problem Statement
There is a need for a dedicated system to actively probe and monitor network services. Without such a monitoring solution, it's difficult to maintain visibility into service health, availability, and performance across different network endpoints. This makes it challenging to detect issues proactively and ensure services are running as expected.

## Goals & Objectives

### Project Goals
- **Learning & Skill Development**: Gain hands-on experience building distributed systems, implementing observability patterns, and working with various monitoring platforms
- **Build a Useful Tool**: Create a reliable, maintainable monitoring system that can be used by anyone in the community
- **Open Source Contribution**: Provide a well-documented, open source alternative for service monitoring that others can use, learn from, and contribute to
- **Technical Excellence**: Demonstrate software engineering best practices including clean architecture, comprehensive testing, and clear documentation
- **Scalability Foundation**: Create a system that can grow from monitoring a few services to 100+ services

### User Goals (for potential community users)
- Easily add, modify, or remove monitored endpoints through simple configuration
- Quickly understand system architecture and troubleshoot issues when needed
- Have confidence that metrics are reliably collected and delivered to Observability Platforms
- Learn from well-documented code and architectural decisions

## Success Metrics

### Key Performance Indicators (KPIs)
- **System Uptime**: 99.9% availability - Measured by system self-monitoring
- **Metric Delivery Success Rate**: >99.5% of collected metrics successfully delivered to Observability Platforms - Measured by delivery confirmation logs
- **Configuration Simplicity**: <10 minutes for a new user to add a service with multiple endpoints - Measured from config file edit to active monitoring
- **Scalability**: Capable of monitoring 100+ systems with 50 endpoints each

### Success Criteria
- [ ] System successfully monitors 100+ services with minimal manual intervention
- [ ] Zero data loss incidents for collected metrics
- [ ] New users can understand and modify configurations within 1 day by reading documentation
- [ ] System provides pluggable support for at least 3 different Observability Platforms (users can choose one)
- [ ] Project documentation is comprehensive enough for community contributors to understand and extend the system
- [ ] Code quality and test coverage meet open source best practices (>80% test coverage)

## Target Users

### Primary User
- **Project Owner**: The primary user is the project creator, who will use this system to monitor personal services and infrastructure. The system serves as both a practical tool and a learning platform for distributed systems and observability concepts.

### Potential Community Users
- **DevOps Engineers**: Individuals or small teams looking for a simple, self-hostable monitoring solution. They need a predictable system that clearly documents its behavior and failure modes.
- **SRE Engineers & Hobbyists**: Users seeking a monitoring system as part of their service reliability toolkit or home lab setup. They need confidence that metrics are accurately collected and delivered.
- **Students & Learners**: Developers interested in learning about monitoring systems, observability, and distributed systems architecture through a well-documented open source project.
- **Contributors**: Open source contributors who want to extend the system with new features, protocols, or platform integrations.

## User Stories & Use Cases

### User Story 1
**As a** system administrator or hobbyist
**I want to** add a new web service with multiple endpoints to monitoring using a configuration file
**So that** I can quickly establish monitoring for newly deployed services

**Acceptance Criteria**:
- [ ] Can define a service with multiple HTTP endpoints in a configuration file
- [ ] Can specify custom timeout values per endpoint
- [ ] Configuration changes are validated before being applied
- [ ] System detects and applies configuration changes without restart (or with minimal downtime)

### User Story 2
**As a** user
**I want to** understand what went wrong if metric collection fails
**So that** I can quickly troubleshoot and restore monitoring

**Acceptance Criteria**:
- [ ] Clear logging of probe failures with specific error messages
- [ ] Visibility into metric delivery status to Observability Platforms
- [ ] System maintains its own health metrics that can be monitored
- [ ] Documentation clearly describes component responsibilities and failure modes

### User Story 3
**As a** user
**I want to** choose which Observability Platform to send metrics to
**So that** I can use my preferred platform without being locked into a specific vendor

**Acceptance Criteria**:
- [ ] Can configure one Observability Platform in configuration
- [ ] System supports at least 3 common platforms (e.g., Prometheus, Datadog, Grafana Cloud)
- [ ] Switching platforms only requires configuration change (no code changes)
- [ ] Platform-specific configuration is clearly documented

### User Story 4
**As a** user
**I want to** configure probe frequency at different levels (global, service, endpoint)
**So that** I can use a simple default for most cases while customizing frequency for critical or special endpoints based on importance

**Acceptance Criteria**:
- [ ] Can configure a global default probe interval (e.g., every 5 minutes)
- [ ] Can optionally override the global interval at service level
- [ ] Can optionally override service or global interval at endpoint level
- [ ] Configuration lookup follows clear precedence: Endpoint > Service > Global
- [ ] Minimum and maximum probe intervals are documented
- [ ] System respects configured intervals reliably

## Requirements

### Functional Requirements

#### Must Have (P0)
- **REQ-001**: HTTP endpoint probing
  - **Rationale**: Core functionality for monitoring web services
  - **Acceptance Criteria**:
    - System can make HTTP/HTTPS requests to configured endpoints
    - Collect response time (latency) in milliseconds
    - Collect HTTP status code
    - Support standard HTTP methods (GET, POST, HEAD)
    - Handle connection timeouts and errors gracefully

- **REQ-002**: Hierarchical probe interval configuration
  - **Rationale**: Most services can share a common probe interval, but critical services or endpoints may need custom frequencies based on importance
  - **Acceptance Criteria**:
    - Global default probe interval can be configured (default: 5 minutes)
    - Service-level interval can optionally override global default
    - Endpoint-level interval can optionally override service or global setting
    - Configuration precedence is clearly defined: Endpoint > Service > Global
    - If endpoint has no interval configured, use service interval; if service has none, use global
    - Intervals can range from 1 mins to 1 hour
    - System accurately maintains configured intervals at all levels

- **REQ-003**: Configuration file management
  - **Rationale**: Initial phase requires simple, version-controllable configuration with clear hierarchy. Configuration must be easily understandable by humans and support comments for documentation.
  - **Acceptance Criteria**:
    - Configuration format must support comments (for documenting settings and providing examples)
    - Configuration format must be human-readable and intuitive (TOML is recommended but not required; developer can choose the most suitable format)
    - Users with system configuration experience can understand the config structure and usage within 10-20 seconds of reading it
    - Global configuration section for default settings (e.g., default probe interval)
    - Can define multiple services, each with optional service-level overrides (e.g., probe interval)
    - Each service can contain multiple endpoints with endpoint-specific configuration
    - Endpoint configuration must include: URL, timeout (mandatory)
    - Endpoint configuration may include: HTTP method, custom headers, probe interval (optional overrides)
    - Configuration validation before application with clear precedence rules
    - Clear error messages for invalid configurations (e.g., missing mandatory timeout)

- **REQ-004**: Pluggable Observability Platform support
  - **Rationale**: Different users prefer different Observability Platforms. The system architecture must be designed to support multiple platform types through a pluggable adapter pattern, allowing users to choose their preferred platform via configuration.
  - **Acceptance Criteria**:
    - Architecture uses pluggable adapter/exporter pattern for platform integration
    - System sends metrics to exactly one platform at runtime (configured in config file)
    - Initial implementation provides adapters for at least 3 platforms (e.g., Prometheus, Datadog, Grafana Cloud)
    - Switching platforms requires only configuration change and system restart (no code changes or recompilation needed)
    - Each platform adapter implements a common interface for metric delivery
    - Retry logic for failed deliveries to the configured platform

- **REQ-005**: Multi-endpoint support per service
  - **Rationale**: Modern services often expose multiple endpoints (health, metrics, API routes)
  - **Acceptance Criteria**:
    - Single service definition can include multiple endpoints
    - Each endpoint can have independent configuration (path, method, timeout)
    - Collected metrics clearly associate with service and endpoint

- **REQ-006**: System health and observability
  - **Rationale**: The monitoring system itself must be monitorable
  - **Acceptance Criteria**:
    - Exposes its own health metrics (probe success rate, delivery success rate, system resource usage)
    - Structured logging for troubleshooting
    - Clear documentation of operational metrics

#### Should Have (P1)
- **REQ-008**: Custom HTTP headers support
  - **Rationale**: Endpoints often require authentication or custom headers specific to that endpoint
  - **Acceptance Criteria**:
    - Can specify custom HTTP headers at endpoint level only (no global or service-level headers)
    - Support for basic authentication headers
    - Support for API key headers and bearer tokens
    - Sensitive header values should support environment variable substitution or external secrets management

#### Nice to Have (P2)
- **REQ-007**: Configuration hot-reload
  - **Rationale**: As the system scales and configuration changes become more frequent, avoiding downtime will become important. Initial version can require restart.
  - **Acceptance Criteria**:
    - Configuration changes detected automatically or via signal
    - Changes applied without stopping metric collection
    - Invalid configuration does not crash the system
  - **Note**: Initial implementation may require system restart for configuration changes (downtime < 5 minutes is acceptable given typical 5-minute probe intervals and low configuration change frequency)

- **REQ-009**: Web UI for configuration management
  - **Rationale**: Improves accessibility for users less comfortable with configuration files
  - **Acceptance Criteria**:
    - Web interface for viewing monitored services
    - Web interface for adding, editing, deleting services and endpoints
    - Changes made in UI are persisted to configuration

- **REQ-010**: Protocol extensibility (gRPC, TCP, etc.)
  - **Rationale**: Future monitoring needs may include non-HTTP protocols
  - **Acceptance Criteria**:
    - Architecture supports pluggable protocol handlers
    - gRPC health check protocol support
    - Each protocol can define its own metrics

- **REQ-011**: Configurable metric retention/buffering
  - **Rationale**: Handle temporary Observability Platform unavailability
  - **Acceptance Criteria**:
    - Buffer metrics locally if delivery fails
    - Configurable buffer size and retention duration
    - Automatic buffer flush when platform becomes available

### Non-Functional Requirements

- **Performance**:
  - System must handle probing 100+ services (with up to 50 endpoints each) with 5-minute probe intervals
  - Metric delivery latency should be <30 seconds from probe completion to platform delivery
  - CPU and memory usage should be predictable and bounded

- **Security**:
  - Sensitive configuration data (API keys, passwords) must be stored securely
  - Support for secrets management systems (e.g., HashiCorp Vault, Kubernetes Secrets)
  - HTTPS/TLS for all external communications
  - Authentication for API and UI access (future)

- **Scalability**:
  - Architecture should support horizontal scaling (initial implementation may be single-instance)
  - Clear documentation on scaling approach for future growth beyond 100 services
  - No hard-coded limits that prevent scaling

- **Usability**:
  - Configuration format is human-readable and well-documented
  - Error messages are clear and actionable
  - Operational runbook documenting common tasks and troubleshooting

- **Reliability**:
  - 99.9% uptime target
  - Graceful degradation (e.g., continue probing even if one platform delivery fails)
  - Automatic recovery from transient failures
  - No single point of failure in architecture design

- **Maintainability**:
  - Clear separation of concerns (probe scheduler, protocol handlers, metric exporters)
  - Comprehensive unit and integration tests
  - Code documentation and architecture decision records (ADRs)
  - Simple deployment process (containerized, infrastructure-as-code)

### Data Requirements

- **Metrics Data**:
  - Each probe result includes: timestamp, service name, endpoint URL, protocol type, latency (ms), status code or error, metadata (tags)
  - Metrics should follow common standards (e.g., Prometheus naming conventions) where applicable
  - No PII (Personally Identifiable Information) should be collected in metrics

- **Configuration Data**:
  - **Global settings**: default probe interval (fallback for all services and endpoints)
  - **Service definitions**: service name, description, tags, optional probe interval override
  - **Endpoint definitions** (per service):
    - Mandatory: URL, timeout
    - Optional: HTTP method, custom headers, probe interval override, expected status codes
  - **Platform settings**: platform type, endpoint, authentication, enabled/disabled

  **Configuration Hierarchy & Precedence**:
  - Probe interval: Endpoint-level > Service-level > Global default
  - Timeout: Must be explicitly set at endpoint level (no inheritance)
  - Custom headers: Endpoint-specific only (no global or service-level headers)
  - Lookup logic: When determining probe interval for an endpoint, system checks endpoint config first, then service config, finally global config

- **Retention**:
  - Configuration data: persisted indefinitely, version controlled
  - Metrics data: immediately forwarded to Observability Platforms (no long-term storage in monitoring system)
  - Logs: retained for 30 days minimum for troubleshooting

## User Experience Considerations

- **Simplicity First**: The system should be simple to understand and operate. Favor explicit configuration over "magic" behavior. This makes it easier for learners and contributors.
- **Fail-Safe Defaults**: Default configuration values should be safe and sensible (e.g., reasonable timeouts, moderate probe frequencies). Users should be able to get started quickly with minimal configuration.
- **Clear Feedback**: When something goes wrong, logs and error messages should clearly explain what happened and how to fix it. Educational error messages benefit both users and learners.
- **Progressive Disclosure**: Start with simple configuration file usage. API and UI can be added later without disrupting existing workflows.
- **Operational Transparency**: Users should always know what the system is doing (via logs and self-metrics). This is especially important for learning and debugging.
- **Easy Onboarding**: Documentation should enable a new user to deploy and configure their first monitored service within 30 minutes.
- **Community-Friendly**: Code should be well-documented, architecture should be clearly explained, and contribution guidelines should be welcoming to new contributors.

## Scope

### In Scope
- HTTP/HTTPS endpoint probing with latency and status code collection
- Configuration file-based service and endpoint management
- Configurable probe intervals per service
- Multi-endpoint support per service (up to ~50 endpoints)
- Pluggable Observability Platform adapters (support for multiple platforms; configured to use one at a time)
- System self-monitoring and health metrics
- Structured logging for operations and troubleshooting
- Basic secrets management for configuration
- Documentation: architecture overview, configuration guide, operational runbook

### Out of Scope
- RESTful API for configuration management (deferred to future versions)
- Alerting and notification (handled by Observability Platforms)
- Long-term metric storage (handled by Observability Platforms)
- Complex probe logic (e.g., stateful multi-step workflows, browser-based checks)
- Distributed tracing or log collection
- Built-in dashboards or visualization
- User authentication and RBAC in initial version (required for API/UI in future)
- Advanced scheduling (e.g., time-based rules, conditional probing)

### Future Considerations
- RESTful API for programmatic configuration management (enables automation and future UI development)
- Web UI for configuration and service management
- Support for additional protocols: gRPC, TCP, database health checks
- Horizontal scaling and distributed deployment
- Advanced retry and circuit breaker logic
- Integration with incident management systems
- Support for probe scheduling based on time windows or conditions

## Assumptions

- Users are comfortable with configuration files and version control (Git)
- Users have access to at least one Observability Platform (free tiers of cloud platforms or self-hosted options like Prometheus are acceptable)
- Network connectivity from monitoring system to target services is generally reliable
- Environment variables or simple file-based secrets are acceptable for initial version (integration with advanced secrets management can be added later)
- The 100+ services and ~50 endpoints per service scale is the target capability; massive scale (1000s of services) is not an immediate requirement
- Users deploying this system have basic familiarity with containerization (Docker) or can run Go binaries
- Configuration changes are infrequent (monthly or less), making short restart downtime (< 5 minutes) acceptable for initial versions

## Constraints

- System must be easy to deploy in various environments (Docker container, standalone binary, or Kubernetes)
- Must integrate with common Observability Platforms using their standard APIs/protocols without requiring changes to those platforms
- Configuration file format should be backward compatible as the system evolves (or provide migration tools)
- System should not introduce significant network load on monitored services (reasonable probe frequency limits)
- Must be resource-efficient enough to run on modest hardware (e.g., small VPS or home server)

## Dependencies

- **Observability Platform APIs**: System depends on APIs or protocols (e.g., Prometheus remote write, Datadog API, Grafana Cloud) being available and stable
- **Network Infrastructure**: Reliable network connectivity to reach monitored services
- **Runtime Environment**: Docker runtime or ability to run compiled Go binaries (or Kubernetes for advanced deployments)
- **Secrets Management** (optional): If using external secrets management (e.g., Vault, Kubernetes Secrets), depends on that system's availability

## Risks & Mitigations

| Risk | Impact | Likelihood | Mitigation Strategy |
|------|--------|------------|---------------------|
| Observability Platform API changes break integration | High | Low | Use stable, versioned APIs; implement graceful degradation; monitor for API deprecation notices; maintain compatibility layers |
| System becomes a single point of failure | Medium | Medium | Design for high availability from the start; implement self-healing; provide clear documentation for redundant deployments |
| Configuration errors cause monitoring outages | Medium | Medium | Implement robust configuration validation; provide dry-run mode; maintain configuration version history for rollback |
| Probe traffic impacts monitored services | Medium | Low | Implement configurable rate limiting; document best practices for probe intervals; provide warnings for aggressive configurations |
| Scaling beyond initial 100 services requires major rework | Medium | Medium | Design architecture with horizontal scaling in mind from the start; document scaling approaches; prototype scaling early |
| Limited community adoption or contributions | Low | Medium | Maintain comprehensive documentation; provide clear contribution guidelines; actively engage with users; demonstrate active maintenance |
| Project scope creep affecting core simplicity | Medium | High | Stay focused on core monitoring functionality; clearly define out-of-scope features; prioritize maintainability over features |

## Timeline

### Milestones
- **M1: Architecture Design & Prototype**: Design system architecture, choose technology stack, build proof-of-concept probe and single platform integration
- **M2: Core Implementation**: Implement HTTP probing, configuration file parsing, basic metric export to 1-2 platforms
- **M3: Multi-Platform & Robustness**: Add support for 3+ platforms, implement error handling, retry logic, self-monitoring
- **M4: Beta Testing**: Deploy to staging environment, monitor 10-20 real services, gather feedback from DevOps/SRE team
- **M5: Production Rollout**: Deploy to production environment, progressively onboard services to monitoring, establish operational procedures

### Release Plan
- **Alpha**: Internal prototype with basic HTTP probing and single platform integration - used for architectural validation
- **Beta**: Feature-complete version deployed to staging, monitoring initial set of production services - used for validation and feedback
- **General Availability**: Production deployment with comprehensive service coverage and operational procedures established

## Open Questions
- [ ] Which Observability Platforms should be prioritized for initial support? (Prometheus, Datadog, Grafana Cloud, others?)
- [ ] What is the preferred secrets management approach? (Environment variables, Vault, Kubernetes Secrets, etc.)
- [ ] Should the system be deployed as a single instance initially, or designed for multi-instance from the start?
- [ ] Are there specific network security requirements (e.g., egress restrictions, proxy requirements)?
- [ ] Are there existing service discovery mechanisms (e.g., Kubernetes Service Discovery, Consul) that should be integrated?

## Appendix

### References
- Observability Platform documentation (Prometheus, Datadog, Grafana, etc.)
- Internal DevOps/SRE runbooks and operational procedures
- Industry best practices for service monitoring and observability

