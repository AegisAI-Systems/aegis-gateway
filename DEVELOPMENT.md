# Development Workflow

## Roles

- Project owner: final authority for scope, architecture decisions, security trade-offs, merges, and releases.
- ChatGPT: architecture, specifications, ADRs, threat models, interface contracts, acceptance criteria, and design review.
- Claude Code: implementation, tests, documentation, and focused refactoring.
- Codex: independent verification against the original specification and acceptance criteria.
- GitHub Actions: repeatable CI enforcement.

AI review is assistance, not a substitute for human review or security controls.

## Feature lifecycle

1. Define the objective, scope, non-goals, interfaces, security requirements, failure behavior, performance expectations, tests, and acceptance criteria.
2. Review and approve the design and relevant ADRs.
3. Implement on a short-lived branch.
4. Run implementation-side checks.
5. Independently verify against the original specification. Verification must not rely only on the implementer's summary.
6. Resolve findings and rerun checks.
7. Open or update a pull request with test evidence and risk notes.
8. Merge only after owner approval and required CI checks.

## Branches and commits

Use short-lived branches such as `feat/<name>`, `fix/<name>`, `security/<name>`, and `docs/<name>`. Keep `main` in a coherent, reviewable state.

Use Conventional Commits:
- `feat:` new functionality
- `fix:` bug fixes
- `test:` tests
- `docs:` documentation
- `refactor:` behavior-preserving restructuring
- `build:` build system and dependencies
- `ci:` automation
- `security:` security controls
- `perf:` performance
- `chore:` maintenance

Every active development day should produce meaningful progress, not artificial or empty commits. Tests belong with the behavior they verify.

## Pull request requirements

A PR should include:
- linked issue or specification;
- scope and non-goals;
- design summary;
- security and compatibility impact;
- tests and exact commands/results;
- operational or migration notes where relevant.

## Secrets and releases

Never commit credentials, private keys, tokens, real customer data, or raw production prompts. Use local environment files excluded from version control and a managed secrets solution in production. Releases require explicit owner approval.

## Manual graceful-shutdown test (M0)

The automated test `serve_terminates_after_shutdown_trigger` (in `crates/gateway-server/src/lib.rs`) verifies that `serve` stops and returns after its injected shutdown future resolves. It does **not** exercise the OS signal listener in `main.rs`, so signal handling is verified manually with the procedure below. Repeat it whenever `shutdown_signal` or `serve` changes.

1. Start the server and expect a log line `Aegis Gateway is listening`.
   - **Windows (CMD):** port `8080` can fail with a socket permission error on some Windows machines, so use `127.0.0.1:18080`:
     ```
     set AEGIS_GATEWAY_BIND=127.0.0.1:18080
     cargo run -p gateway-server
     ```
   - **Unix:** use the default address (`127.0.0.1:8080`): `cargo run -p gateway-server`.
2. Confirm it serves; the response must be `{"status":"ok"}`.
   - **Windows:** `curl http://127.0.0.1:18080/health/live`
   - **Unix:** `curl http://127.0.0.1:8080/health/live`
3. Send the shutdown signal:
   - **Windows:** press `Ctrl+C` in the same terminal that is running the server. (Do not use `Stop-Process` or Task Manager; those kill the process without running the handler.)
   - **Unix:** run `kill -TERM <pid>` (or `kill -INT <pid>`, or press `Ctrl+C`) from another shell.
4. Expected: logs `shutdown signal received`, then `Aegis Gateway shutdown complete`; the process exits with code 0 within a few seconds (`echo $?` on Unix, `echo %ERRORLEVEL%` in CMD). Afterwards the port no longer accepts connections.
5. Failure: the process keeps running more than about 10 seconds after the signal, exits non-zero, panics, or exits without logging `shutdown complete`. Also repeat with an open keep-alive connection (`curl` with `--keepalive-time`, or a held-open TCP connection); a hang here is a failure.
