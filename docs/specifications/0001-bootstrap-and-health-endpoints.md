# Specification 0001: Gateway Bootstrap and Health Endpoints

- Status: Draft for owner review
- Target milestone: Gateway M0 — executable foundation
- Related ADR: [0001 Initial Architecture](../adr/0001-initial-architecture.md)

## 1. Objective

Create the smallest production-minded Rust workspace that can build, run, expose health endpoints, shut down gracefully, and be tested locally. This milestone establishes engineering conventions without prematurely implementing provider proxying or policy behavior.

## 2. Scope

### In scope

- Cargo workspace using the Rust 2024 edition and a pinned minimum supported Rust version selected during implementation.
- Initial crates:
  - `crates/gateway-core`: framework-independent domain types and configuration validation.
  - `crates/gateway-server`: Axum HTTP binary and composition root.
- Tokio runtime and Axum HTTP server.
- Configuration loaded from environment variables with safe defaults for local development.
- `GET /health/live`: returns success when the process is alive and serving.
- `GET /health/ready`: returns success only when required startup checks have completed.
- Graceful shutdown on Ctrl+C / termination signal.
- Structured, sanitized tracing; no request body or credential logging.
- Unit and integration tests for configuration and health behavior.
- GitHub Actions CI for formatting, Clippy, and tests.

### Explicitly out of scope

- Provider API calls or model routing.
- Authentication, tenant management, API keys, and user-facing inference endpoints.
- Persistent storage, Redis, NATS, control-plane connectivity.
- Prompt inspection, PII detection, policy engine, and tool execution.
- Kubernetes manifests, Helm charts, and production deployment claims.

## 3. Functional requirements

1. The workspace builds with stable Rust and the committed toolchain policy.
2. The server binds to a configurable address; local default is `127.0.0.1:8080`.
3. Invalid configuration produces a clear startup error and non-zero process exit.
4. Liveness is independent of external services.
5. Readiness is false until initialization completes; in this milestone, initialization consists only of validated configuration and successful server startup.
6. The server handles Ctrl+C and performs graceful HTTP shutdown.
7. Health responses contain a minimal status field and do not expose environment variables, filesystem paths, secrets, or internal diagnostics.
8. The server does not log request bodies, authorization headers, cookies, or provider credentials.

## 4. HTTP contract

### GET /health/live

- Success: HTTP 200.
- Content type: `application/json`.
- Response: `{"status":"ok"}`.

### GET /health/ready

- HTTP 200 when ready.
- HTTP 503 when not ready.
- Content type: `application/json`.
- Response shape: `{"status":"ready"}` or `{"status":"not_ready"}`.

These endpoints are operational probes, not authenticated business APIs. They must not return diagnostic internals.

## 5. Architecture constraints

- Keep `gateway-core` independent of Axum and HTTP transport types.
- Keep the binary/composition root in `gateway-server`.
- Do not introduce async traits or dynamic dispatch without a concrete use case.
- Keep configuration parsing separate from runtime startup.
- Avoid global mutable state.
- No unsafe Rust.
- Dependencies must be justified and kept minimal.

## 6. Security and reliability

- Bind to loopback by default; non-loopback binding must be an explicit configuration choice.
- Do not include secrets in Debug output or error messages.
- Apply a bounded request body limit even though health routes do not consume bodies.
- Use graceful shutdown and avoid detached background tasks.
- Health endpoints must not perform expensive work or expose detailed component inventory.

## 7. Tests

### Unit tests

- Valid and invalid bind address/configuration cases.
- Configuration defaults.
- Readiness state transitions if represented as a state abstraction.

### Integration tests

- Liveness returns HTTP 200 and the exact minimal JSON response.
- Readiness returns the correct status code and response.
- Unknown route returns a controlled not-found response.
- Server shutdown completes without hanging.

### Quality gates

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## 8. Acceptance criteria

- [ ] Workspace builds on the documented stable Rust toolchain.
- [ ] Both crates have clear dependency direction.
- [ ] Health endpoint contracts match this specification.
- [ ] Configuration validation fails safely.
- [ ] Graceful shutdown is covered by an integration test or documented test strategy.
- [ ] No secrets or request payloads appear in logs.
- [ ] All quality gates pass in CI.
- [ ] README includes local run instructions.
- [ ] Codex independently verifies implementation against this specification.

## 9. Open questions

- Confirm minimum supported Rust version after checking current stable toolchain and dependency MSRVs.
- Decide whether readiness state needs a reusable abstraction now or can remain local to the server until dependencies exist.
- Confirm whether the default bind address remains loopback-only for all development profiles.
