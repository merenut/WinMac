# Setup

## Prerequisites

- Rust toolchain with Cargo
- Wine or a Wine-compatible distribution for macOS
- SteamCMD when installing Steam apps

## Local Commands

```bash
cargo test
cargo run -- check
cargo run -- steamcmd install <app_id> --dry-run
cargo run -- wine run /path/to/Game.exe --prefix ./prefixes/<name> --dry-run
```

## Environment

```bash
export WINMAC_WINE=/path/to/wine
export WINMAC_STEAMCMD=/path/to/steamcmd
export WINMAC_LIBRARY="$PWD/library"
export WINEPREFIX="$PWD/prefixes/default"
```

`library/`, `prefixes/`, and `steamcmd/` are ignored because they are local runtime state.
