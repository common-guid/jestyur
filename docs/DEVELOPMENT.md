# Developer Guide

## Local setup
Install build/runtime prerequisites:
```sh
sudo apt update
sudo apt install -y cargo rustc just libxkbcommon-dev libwayland-dev libudev-dev pkg-config libinput-gestures ydotool
```

## Architecture overview
- `src/models.rs`: gesture domain model (`GestureType`, `Direction`, `ActionPayload`, `GestureRule`).
- `src/parser.rs`: reads/parses `~/.config/libinput-gestures.conf`.
- `src/writer.rs`: serializes and writes rules while preserving non-rule lines/comments when feasible.
- `src/daemon.rs`: dependency checks + user systemd daemon lifecycle control.
- `src/main_window/`: standalone COSMIC app UI and update logic.
- `src/applet/`: COSMIC panel applet UI, watcher subscription, and command spawning.

## Entrypoints
- `src/main.rs` -> `cosmic-gesture-manager`
- `src/bin/cosmic-gesture-manager-applet/main.rs` -> `cosmic-gesture-manager-applet`

## Common commands
```sh
cargo check --all-targets
cargo test --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
just build-release
```

## Installation during development
```sh
just build-release
sudo just install
```

## Packaging
Phase 6 packaging metadata is maintained in:
- `Cargo.toml` -> `[package.metadata.deb]`
- `resources/app.desktop`
- `resources/applet.desktop`
- `resources/app.metainfo.xml`

Build for packaging validation:
```sh
just build-release
cargo deb
```

## Development safety mode
Set `COSMIC_GESTURE_MANAGER_DRY_RUN=1` to prevent daemon/system command execution.

## Project workflow note
Repository policy in `AGENTS.md` requires running the dev logbook script after each code/architecture change:
```sh
bash .skills/dev-logbook/scripts/log.sh "<Title>" "<Summary>"
```
