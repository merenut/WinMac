# WinMac AI Development Lifecycle

This repo uses a lightweight version of the AI-DLC seed from `queen-of-code/AI-DLC`. The goal is not ceremony; it is a reliable loop that keeps Codex and humans aligned on what is being built, why it matters, and how it will be verified.

## Artifacts

| Artifact | Path | Purpose |
|----------|------|---------|
| Product Spec | `feature/<slug>/product-spec.md` | User outcome, scope, and success criteria |
| Tech Spec | `feature/<slug>/tech-spec.md` | One implementable engineering slice |
| ADR | `adr/NNNN-title.md` | Durable architecture or workflow decision |
| PR | GitHub pull request | Review surface for code, tests, and spec links |

## Phases

### Plan

Define the user-visible outcome before implementation. For WinMac, good Product Specs describe the player/developer workflow, supported game or tool scenario, success criteria, and what is intentionally out of scope.

Output: `feature/<slug>/product-spec.md`.

### Design

Translate the approved Product Spec into one small technical slice. Call out command behavior, config/env variables, filesystem impact, error handling, test strategy, and risks around user-owned Wine prefixes or game installs.

Output: `feature/<slug>/tech-spec.md`.

### Build and Test

Implement to the Tech Spec. Prefer testable command construction and dry-run behavior before process execution. Keep the CLI help, README examples, and tests synchronized.

Required local checks:

```bash
cargo fmt --check
cargo test
```

### Review

Review against the Tech Spec, not just against taste. Check that every acceptance criterion is covered by tests, examples, or a clear manual validation note.

### Ship and Learn

Before release, verify the Product Spec success criteria. After a meaningful change, update README usage, docs, and ADRs so the next agent does not rediscover the same context.

## Done Criteria

A feature is done when:

- The Product Spec and Tech Spec are linked from the PR.
- `cargo fmt --check` and `cargo test` pass.
- External commands have dry-run coverage unless real execution was explicitly required.
- README/help text reflects the user-facing behavior.
- New durable decisions are captured in `adr/`.
