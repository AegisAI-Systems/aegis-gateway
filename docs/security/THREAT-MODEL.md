# Aegis Gateway Threat Model

- Status: Initial baseline; must evolve with implementation.
- Scope: Gateway request path and provider integrations.

## Assets

- API credentials and provider secrets.
- Authenticated principal and tenant identity.
- Policy configuration and authorization decisions.
- Prompts, completions, embeddings, and tool metadata.
- Availability, resource capacity, and audit integrity.

## Trust boundaries

- External clients to gateway ingress.
- Gateway to identity and policy components.
- Gateway to third-party model providers.
- Gateway to optional tools and downstream services.
- Runtime process to logs, traces, metrics, and audit sinks.
- Control plane to gateway configuration, when enabled.

## Threat scenarios and baseline controls

| Threat | Baseline control |
|---|---|
| Credential theft or replay | Secret handling, rotation support, transport security, scoped credentials |
| Cross-tenant access | Tenant binding to authenticated principal; tenant-scoped authorization tests |
| Prompt injection | Treat content as untrusted; risk signals; independent tool authorization |
| Unauthorized tool execution | Trusted capability checks outside model output |
| Request or stream exhaustion | Body limits, concurrency limits, deadlines, bounded queues, cancellation |
| Provider compromise or malformed response | Strict parsing, response limits, timeouts, adapter isolation |
| Sensitive data leakage | Redaction before telemetry; no raw prompt logging by default |
| Policy bypass | Centralized deterministic enforcement and negative-path tests |
| Telemetry outage | Bounded, non-blocking export with explicit loss/backpressure policy |

## Security limitations

Prompt-injection detection cannot guarantee that a prompt or agent is safe. A gateway cannot prove provider behavior. Hashes and audit records do not establish that content is benign. Strong isolation for arbitrary code execution belongs in a separate constrained runtime, not in the gateway process.

## Required follow-up

Before production use, define a data-flow diagram, attacker capabilities, abuse cases, key management, deployment assumptions, retention policy, incident response, and security test plan.
