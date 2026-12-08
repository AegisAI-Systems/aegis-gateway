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
