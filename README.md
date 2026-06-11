# COSMIC Gesture Manager
Native COSMIC tooling for configuring `libinput-gestures` rules and controlling the daemon from both a standalone window and a panel applet.

## What this project includes
- **Standalone configuration app** (`cosmic-gesture-manager`) for creating/editing/deleting gesture rules.
- **COSMIC panel applet** (`cosmic-gesture-manager-applet`) with:
  - master daemon toggle,
  - quick launch into the configuration window,
  - live config-file watch and reload.
- **Backend modules** for:
  - parsing/writing `~/.config/libinput-gestures.conf`,
  - restarting `libinput-gestures.service` after saves,
  - dependency checks for `libinput-gestures` and `ydotool`.

## Requirements and prerequisites
### Runtime prerequisites
- Linux with COSMIC/Wayland (Pop!_OS COSMIC target environment).
- `libinput-gestures` installed and available in `PATH`.
- `ydotool` installed and available in `PATH`.
- A working user-level systemd service: `libinput-gestures.service`.

Recommended:
- User has the required permissions/group membership for input tooling on your distro (commonly `input`).

### Build prerequisites
```sh
sudo apt update
sudo apt install -y cargo rustc just libxkbcommon-dev libwayland-dev libudev-dev pkg-config libinput-gestures ydotool
```

## Installation methods
### 1) Run from source (no system install)
```sh
# Standalone configuration window
cargo run --release --bin cosmic-gesture-manager

# COSMIC panel applet
cargo run --release --bin cosmic-gesture-manager-applet
```

### 2) Install from source into the local system layout
```sh
just build-release
sudo just install
```

### 3) Build and install a `.deb` package
```sh
cargo install cargo-deb
just build-release
cargo deb
sudo apt install ./target/debian/cosmic-gesture-manager_*.deb
```

### 4) Distribution/package-maintainer flow (offline/vendor)
```sh
just vendor
just build-vendored
just rootdir=debian/cosmic-gesture-manager prefix=/usr install
```

## User usage
See full guide: `docs/USAGE.md`

Quick start:
```sh
# Start the configuration app
cosmic-gesture-manager

# Start the applet binary manually
cosmic-gesture-manager-applet
```

### Behavior summary
- Save actions in the config window persist to `~/.config/libinput-gestures.conf`.
- Successful save triggers daemon restart (`systemctl --user restart libinput-gestures.service`).
- Applet toggle controls daemon start/stop.
- Applet watches config file changes and reloads local applet state.

### Dry-run mode (development safety)
`COSMIC_GESTURE_MANAGER_DRY_RUN=1` can be used to avoid executing system commands while testing:
```sh
COSMIC_GESTURE_MANAGER_DRY_RUN=1 cosmic-gesture-manager
COSMIC_GESTURE_MANAGER_DRY_RUN=1 cosmic-gesture-manager-applet
```

## Developer documentation
See full guide: `docs/DEVELOPMENT.md`

Core commands:
```sh
cargo check --all-targets
cargo test --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
just build-release
```

## Directory structure and composition
```text
src/
  main.rs                                   # Standalone app entrypoint
  bin/cosmic-gesture-manager-applet/main.rs # Applet entrypoint
  main_window/                              # Phase 4 standalone UI modules
    mod.rs
    update.rs
    components/
      card.rs
      drawer.rs
  applet/                                   # Phase 5 applet integration modules
    mod.rs
    view.rs
    update.rs
    watcher.rs
  daemon.rs                                 # Phase 3 daemon/service control
  parser.rs                                 # Phase 2 config parser
  writer.rs                                 # Phase 2 config writer
  models.rs                                 # Phase 2 domain models
  lib.rs                                    # Shared library exports

resources/
  app.desktop
  applet.desktop
  app.metainfo.xml
  icon.svg

docs/
  USAGE.md
  DEVELOPMENT.md
```

## Packaging
Debian packaging metadata is declared in `Cargo.toml` under `[package.metadata.deb]`, including:
- binaries under `/usr/bin/`,
- app desktop entry under `/usr/share/applications/`,
- applet descriptor under `/usr/share/cosmic/applets/`.

## Localization
Fluent is used for localization. Translation files are under `i18n/` (for example `i18n/en`).
