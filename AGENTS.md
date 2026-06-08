# AGENTS.md — COSMIC Gesture Manager

## Project Overview

**COSMIC Gesture Manager** is a native Pop!_OS 24.04 (COSMIC Epoch / Wayland) application that provides a graphical configuration interface for `libinput-gestures`, allowing users to map multi-touch trackpad gestures to keyboard macros, shell commands, or predefined system actions.

**Key Documentation:**
- `PRD.md` — Full product requirements and system topology
- `spec.md` — Technical specification with data models and interfaces
- `UX.md` — User journey flows and wireframes
- `implementation_plan.md` — Phased implementation roadmap

**Tech Stack:**
- GUI: Rust with `libcosmic` (Iced framework)
- Backend: `libinput-gestures` daemon
- Input emulation: `ydotool`
- Service management: `systemd` (user-level)

---

## Critical Agent Protocols

### 1. Dev Logbook — Mandatory After Every Change

Any time a code or architecture change is made to this repository, the agent **MUST** immediately invoke the `.skills/dev-logbook` skill to record the modification.

```bash
bash .skills/dev-logbook/scripts/log.sh "<Title>" "<Brief summary of why and what was changed>"
```

This is non-negotiable. Do not wait to be asked. Log every implementation, refactor, and significant decision as soon as it lands.

### 2. Planning Sessions — Invoke Grill-Me on Ambiguity

During any planning session (creating or editing a plan via `create_plan` or `edit_plans`), if the plan requirements are not **absolutely 100% clear**, the agent **MUST** invoke the `grill-me` skill to get additional information from the human and garner a deeper understanding of the requirements.

Use the skill by reading it:
```
Path: skills/productivity/grill-me/SKILL.md
```

Run `npx skills add mattpocock/skills:productivity/grill-me -g -y` to install it locally if not present.

When invoking, ask questions one at a time and provide recommended answers. Do not proceed with planning until shared understanding is reached.

---

## Architecture Overview

### Components

| Component | Role |
|---|---|
| **Panel Applet** (`cosmic-panel-applet`) | Runs in COSMIC panel; status indicator, live gesture log, quick-toggle |
| **Configuration Window** | Standalone binary for CRUD on gesture mappings |
| **Daemon Controller** | Rust module wrapping `systemctl --user` for `libinput-gestures` service |

### Data Flow

```
User Input (Trackpad) → libinput-gestures (daemon) → ydotool (emulated input) → Wayland compositor
                                ↑
                         cosmic-gesture-manager (config UI)
                                ↑
                     ~/.config/libinput-gestures.conf
```

### Domain Models

Key types in `src/models.rs`:
- `GestureType` — Swipe, Pinch
- `Direction` — Up, Down, Left, Right, In, Out
- `ActionPayload` — KeyboardMacro(String), Command(String)
- `GestureRule` — id, g_type, fingers (3 or 4), direction, payload, enabled

---

## Implementation Phases

See `implementation_plan.md` for the full roadmap. Summary:

| Phase | Focus | Key Files |
|---|---|---|
| Phase 2 | Domain models + config parser | `src/models.rs`, `src/parser.rs`, `src/writer.rs` |
| Phase 3 | Daemon controller + dependency checks | `src/daemon.rs` |
| Phase 4 | Main configuration window (libcosmic) | `src/main_window/` |
| Phase 5 | Applet panel integration | `src/applet/` |
| Phase 6 | Packaging (.deb via `cargo-deb`) | `Cargo.toml` metadata |

---

## Development Workflow

### Build Commands

```bash
# Development build
cargo build

# Release build (via just)
just build-release

# Generate .deb package
cargo deb
```

### Dependency Verification

On startup, the app checks:
1. `which libinput-gestures`
2. `which ydotool`
3. User is in the `input` group (`groups $USER | grep input`)

Missing dependencies lock out configuration controls and show a "Missing Requirements" view with a copyable install command.

### Configuration File

The app reads/writes `~/.config/libinput-gestures.conf`.
- Comment lines (`#`) are preserved on write when feasible
- Rule lines: `gesture <action> <fingers> <direction> <command>`

### Service Lifecycle

- **Master Toggle** → `systemctl --user start|stop libinput-gestures.service`
- **Save Rule** → Write `.conf` → `systemctl --user restart libinput-gestures.service`

### Comp-Layer Conflict Warning

If user configures 4-finger gestures, show a warning banner since `cosmic-comp` owns those natively and both actions may fire simultaneously.

---

## Code Standards

1. **Rust idioms** — Leverage compile-time safety, zero-cost abstractions. Keep baseline memory below 40MB.
2. **User-level only** — Never request root. Guide users through `usermod -aG input $USER` via authentication dialog if needed.
3. **Preserve comments** — When writing config, retain user-written comments where possible.
4. **serde serialization** — Domain models must derive `Serialize`/`Deserialize` for future extensibility.
5. **MVU pattern** — Follow `libcosmic`'s Model-View-Update architecture for all UI components.

---

## Skill Usage Summary

| Skill | When to Use |
|---|---|
| `.skills/dev-logbook` | After EVERY code or architecture change |
| `grill-me` | During planning when requirements aren't 100% clear |
| `find-skills` | When user asks about extending capabilities or finding existing tools |
| `create-skill` | If creating new skills becomes necessary |

---

## Package Installation Paths

- Binary: `/usr/bin/cosmic-gesture-manager`
- Applet descriptor: `/usr/share/cosmic/applets/`
- Desktop entry: `/usr/share/applications/com.system76.CosmicGestureManager.desktop`

The app runs **outside** any sandbox (Flatpak etc.) to allow read/write access to `~/.config/` and `systemctl` commands.