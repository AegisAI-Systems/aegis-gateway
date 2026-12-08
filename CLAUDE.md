# Claude Code Instructions

First read [AGENTS.md](AGENTS.md). It contains the repository-wide engineering and security rules.

## Working protocol

1. Inspect the relevant specification, ADRs, existing code, and tests.
2. State the implementation plan and any security-sensitive assumptions.
3. Implement only the approved scope.
4. Add tests for normal behavior, edge cases, failures, and security boundaries.
5. Update docs and examples when needed.
6. Run relevant formatting, linting, and tests.
7. Report changed files, design decisions, risks, and exact checks/results.

## Boundaries

- Do not invent requirements when a specification is incomplete; identify the gap.
- Do not weaken or delete tests to make implementation pass.
- Do not introduce dependencies without explaining the need and alternatives.
- Do not commit, push, merge, publish releases, alter repository settings, or change secrets unless the user explicitly authorizes that action in the current task.
- Never claim a command or test ran unless it actually ran.
