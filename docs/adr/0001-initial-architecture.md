# ADR 0001: Initial Aegis Gateway Architecture

- Status: Proposed
- Date: 2026-12-08
- Decision owners: Aegis project owner

## Context

Aegis Gateway needs a secure, testable ingress layer for AI model APIs. It must support provider interoperability while preserving trusted identity, tenant isolation, deterministic policy enforcement, bounded resource usage, and streaming behavior.

## Proposed decision

- Build the gateway in Rust using Tokio and Axum.
- Isolate provider-specific behavior behind internal provider contracts.
- Derive tenant context from authenticated principals.
- Keep authentication and policy enforcement independent of model output.
- Treat prompt-injection detection as a risk signal rather than a guarantee.
- Bound request sizes, concurrency, queues, retries, and execution time.
- Sanitize telemetry and avoid collecting raw prompts by default.
- Keep control-plane integration optional for standalone deployments.

## Consequences

This direction prioritizes predictable resource control and explicit security boundaries. It also requires careful async design, clear error contracts, and strong integration tests.

## Review

This ADR is proposed for owner review. Amend or supersede it when interface specifications and implementation evidence justify a change.
