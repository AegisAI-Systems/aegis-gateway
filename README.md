# Aegis Gateway

Secure, high-performance AI API gateway built with Rust.

> Status: early architecture and foundation phase. This repository is not production-ready.

## Purpose

Aegis Gateway provides a controlled ingress layer for applications that use AI model providers. It aims to make authentication, tenant isolation, policy enforcement, provider routing, resource limits, and security telemetry explicit and testable.

## Design goals

- OpenAI-compatible API surface where practical.
- Provider adapters behind stable internal contracts.
- Authentication and tenant context derived from trusted credentials.
- Deterministic policy enforcement independent of model output.
- Rate limits, request budgets, timeouts, and bounded resource usage.
- Streaming with backpressure and cancellation.
- Tool authorization enforced outside the model.
- Sanitized audit events and telemetry; raw prompts are not collected by default.
- Standalone operation, with optional integration into the wider Aegis ecosystem.

## Initial technology direction

- Rust stable and Cargo workspaces.
- Tokio for asynchronous execution.
- Axum for HTTP.
- Serde for serialization.
- OpenAPI 3.1 for the public HTTP contract.

Dependencies will be introduced only when they support a documented requirement.

## Planned API surface

Initial candidates:

- `GET /health/live`
- `GET /health/ready`
- `GET /v1/models`
- `POST /v1/chat/completions`
- `POST /v1/embeddings`

The exact contract, compatibility behavior, error format, streaming semantics, and authentication model will be specified before implementation.

## Security invariants

1. Client-supplied tenant identifiers are never trusted without binding them to an authenticated principal.
2. Model output cannot grant permissions or authorize tool execution.
3. Authentication and policy failures fail closed.
4. Prompt-injection detection is a risk signal, not a guarantee of safety.
5. Request bodies, queues, concurrency, and execution time are bounded.
6. Sensitive values are redacted before logs, traces, metrics, or audit events.
7. Provider failures and telemetry failures must not bypass policy enforcement.

## Repository map

- `docs/architecture/` — system architecture and request flow.
- `docs/adr/` — architecture decision records.
- `docs/specifications/` — feature specifications and acceptance criteria.
- `docs/security/` — threat models and security design.

## Development status

The first milestone establishes repository standards, architecture decisions, security boundaries, and CI. Runtime implementation begins only after the initial contracts and acceptance criteria are reviewed.

## Contributing

Read [AGENTS.md](AGENTS.md), [DEVELOPMENT.md](DEVELOPMENT.md), and [SECURITY.md](SECURITY.md) before making changes. Do not submit secrets, credentials, real customer prompts, or private data.

## License

MIT. See [LICENSE](LICENSE).


## Local development

Requirements: stable Rust with the `rustfmt` and `clippy` components.

Start the server from the repository root:

```powershell
cargo run -p gateway-server
```

The default bind address is `127.0.0.1:8080`. To override it for a deliberate local network setup:

```powershell
$env:AEGIS_GATEWAY_BIND = '127.0.0.1:9090'
cargo run -p gateway-server
```

Check health endpoints:

```powershell
Invoke-RestMethod http://127.0.0.1:8080/health/live
Invoke-RestMethod http://127.0.0.1:8080/health/ready
```

Run quality checks:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Stop the server with Ctrl+C. Do not expose this early development server to an untrusted network.
