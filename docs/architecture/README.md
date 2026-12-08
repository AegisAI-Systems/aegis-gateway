# Aegis Gateway Architecture

## Status

Initial architecture direction. Detailed interfaces and implementation choices require feature specifications and, where appropriate, ADRs.

## Logical request flow

```text
Client
  -> HTTP ingress and request limits
  -> Authentication
  -> Trusted principal and tenant context
  -> Admission control and rate limits
  -> Deterministic policy evaluation
  -> Security inspection and risk signals
  -> Model/provider routing
  -> Provider adapter
  -> Response normalization and streaming
  -> Sanitized audit and telemetry
```

The exact ordering and behavior will be specified per endpoint. No component may bypass authentication or policy enforcement.

## Initial technology direction

- Rust stable and Cargo workspace.
- Tokio for async execution.
- Axum for HTTP ingress.
- Serde for data contracts.
- OpenAPI 3.1 for HTTP API documentation.

## Security and reliability invariants

- Tenant context comes from authenticated identity, not an untrusted request field.
- Model-generated text cannot authorize tools or alter trusted policy.
- Policy decisions are deterministic and independently testable.
- Request and response processing is bounded.
- Streaming supports cancellation and backpressure.
- Telemetry is sanitized and must not block the critical request path.
- Provider errors are normalized without leaking credentials or internal details.
- Optional control-plane connectivity must not become an implicit prerequisite for standalone operation.

## Open decisions

Record material decisions in `docs/adr/`. Do not silently turn an implementation preference into a permanent architecture constraint.
