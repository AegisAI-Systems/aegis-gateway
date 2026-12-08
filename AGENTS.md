# Repository Engineering Instructions

These rules apply to every human and AI contributor.

## Security-first requirements

- Treat client input, prompts, model output, provider responses, tool results, and retrieved content as untrusted.
- Bind tenant identity to the authenticated principal; never trust a client-provided tenant ID by itself.
- Model output must never grant permissions or authorize tool execution.
- Enforce authentication and policy independently of model behavior.
- Fail closed when authentication or authorization cannot be established.
- Bound request sizes, concurrency, queues, retries, execution time, and memory-sensitive operations.
- Redact secrets and personal data before logs, traces, metrics, and audit events.
- Do not log raw prompts or completions by default.
- Treat prompt-injection detection as a risk signal, never as a security guarantee.

## Rust standards

- Prefer safe Rust; justify any unsafe block with a documented safety argument.
- Use explicit error types at crate boundaries.
- Avoid panics in request-handling paths.
- Keep async critical sections free of blocking work.
- Propagate cancellation and enforce timeouts.
- Keep public APIs small and documented.
- Add tests for security boundaries and failure paths.

## Change requirements

- Read the relevant specification and ADRs before implementation.
- Keep changes focused and reviewable.
- Add or update unit, integration, and contract tests with behavior changes.
- Update documentation and examples when interfaces change.
- Never weaken tests merely to make a change pass.
- Report commands actually run and their results; do not claim unexecuted checks.
- Do not commit secrets, credentials, private keys, customer data, or production logs.

## Expected local checks

Run the checks applicable to the changed code:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Git conventions

Use Conventional Commits: feat, fix, test, docs, refactor, build, ci, security, perf, or chore. Do not create empty commits or artificial activity.
