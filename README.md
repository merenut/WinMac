# WinMac

Wine and SteamCMD wrapper for playing Windows games on macOS.

This repo is set up as a small Rust CLI plus an AI-DLC-inspired delivery flow:
plan the feature in `feature/<slug>/product-spec.md`, design the slice in
`feature/<slug>/tech-spec.md`, build with tests, review against the spec, then
capture durable decisions in `adr/`.

## Quick Start

```bash
cargo test
cargo run -- check
cargo run -- steamcmd install 1234 --dry-run
cargo run -- wine run /path/to/Game.exe --prefix ./prefixes/game --dry-run
```

## Configuration

| Variable | Purpose | Default |
|----------|---------|---------|
| `WINMAC_WINE` | Wine executable to run | `wine` |
| `WINMAC_STEAMCMD` | SteamCMD executable to run | `steamcmd` |
| `WINMAC_LIBRARY` | Default game install folder | `./library` |
| `WINEPREFIX` | Wine prefix used by Wine | unset |

## Project Flow

- `docs/AIDLC.md` defines the local Plan -> Design -> Build/Test -> Review -> Ship/Learn loop.
- `feature/_template/` has starter Product and Tech Spec templates.
- `adr/` holds architecture decision records.
- `AGENTS.md` gives Codex/repo-agent instructions tailored to this project.
