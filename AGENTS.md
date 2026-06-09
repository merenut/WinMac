# WinMac Agent Guide

WinMac is a Rust CLI for wrapping Wine and SteamCMD on macOS. Keep the tool small, inspectable, and friendly to dry runs: users should be able to see the exact command before it touches a game install or Wine prefix.

## AIDLC Flow

Use the repo-local AI-DLC pattern from `docs/AIDLC.md`:

1. Plan product behavior in `feature/<slug>/product-spec.md`.
2. Design one implementable unit in `feature/<slug>/tech-spec.md`.
3. Build with tests and keep command construction deterministic.
4. Review implementation against the Tech Spec and CLI examples.
5. Ship only after `cargo test` passes and README/help text matches behavior.
6. Learn by updating docs or ADRs when a decision will matter later.

Use `feature/_template/` when starting new feature folders. Store durable architecture choices in `adr/NNNN-title.md`.

## Repository Conventions

- Language: Rust, edition 2024.
- Public commands should support `--dry-run` before they perform external process work.
- Prefer standard library code until a dependency clearly reduces complexity.
- Keep Wine and SteamCMD paths configurable through environment variables.
- Never assume a Windows game path is safe to mutate; treat install and prefix paths as user-owned data.
- Tests should cover argument parsing and command construction before process execution.

## Issue Tracker

| Field | Value |
|-------|-------|
| System | `github-issues` |
| Work item for a Feature | GitHub issue or chat request linked from `feature/<slug>/product-spec.md` |
| Phase signal | Manual until project automation is added |
| Parent to `feature/<slug>/` | Link the feature folder from the issue body or PR body |
| Automation entry points | None yet |

## Validation

Run before handing off code changes:

```bash
cargo fmt --check
cargo test
```

If a command would invoke Wine, SteamCMD, or game binaries during validation, use `--dry-run` unless the user explicitly asks for a real run.
