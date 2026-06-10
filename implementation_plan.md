# COSMIC Gesture Manager — Agent Implementation Plan

**Notice to Implementing Agent:** Phase 1 (Environment Setup & Scaffolding) has already been completed by the human operator. The `cosmic-gesture-manager` directory, the initial `Cargo.toml` dependencies (including `serde`, `notify`, and standard `libcosmic` packages), and the official COSMIC applet template have been successfully initialized. 

Your objective is to execute Phases 2 through 6 below, maintaining a strict separation between the frontend state (`libcosmic`) and the backend system daemon (`libinput-gestures`).

Here is the Phase 1 section for the environment setup and scaffolding. You can use this to bootstrap the project before handing the `implementation.md` document off to the agent.

> [!warning]
>  **preferably phase  1 handeled by human**
## Phase 1: Environment & Scaffolding

Before writing any Rust, we need to set up the system dependencies and generate the project structure using System76's official template.

**1. Install System Dependencies:**
Ensure your development environment has the necessary Wayland, Iced, and compilation libraries installed natively.

```bash
sudo apt update
sudo apt install -y cargo rustc just libxkbcommon-dev libwayland-dev libudev-dev pkg-config libinput-gestures ydotool

```

**2. Generate the Boilerplate:**
Use `cargo generate` to pull the COSMIC applet template. This automatically creates the `justfile`, desktop entries, and the DBus connection logic required for the Pop!_OS panel.

```bash
cargo generate gh:pop-os/cosmic-applet-template --name cosmic-gesture-manager
cd cosmic-gesture-manager

```

**3. Add Crate Dependencies:**
Update your `Cargo.toml` to include the specific tools needed for file parsing and state syncing.

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
notify = "6.1" # For watching the .conf file for changes

```


---

## Phase 2: Core Domain Models & Configuration Parser
**Goal:** Build the Rust modules that interact with the `~/.config/libinput-gestures.conf` file without any UI dependencies.

1. **Define Data Models (`src/models.rs`):**
   * Create strongly typed Rust structs and enums to represent the configuration file:
     * `GestureType` (Swipe, Pinch)
     * `Direction` (Up, Down, Left, Right, In, Out)
     * `ActionPayload` (KeyboardMacro, Command)
     * `GestureRule` (id, g_type, fingers, direction, payload, enabled)
   * Implement `serde` traits for serialization if necessary.

2. **Implement the Parser (`src/parser.rs`):**
   * Write a file reader for `~/.config/libinput-gestures.conf`.
   * Create parsing logic that ignores comment lines (starting with `#`).
   * Translate valid gesture strings (e.g., `gesture swipe up 3 ydotool key ...`) into a `Vec<GestureRule>`.

3. **Implement the Writer (`src/writer.rs`):**
   * Write logic to serialize a `Vec<GestureRule>` back into the standard `libinput-gestures` text syntax.
   * Ensure the writer safely overwrites or appends to the `.conf` file while preserving any existing user-written comments if programmatically feasible.

---

## Phase 3: Daemon Controller Module
**Goal:** Create a lightweight execution module to manage the background `systemd` user service and verify system requirements.

1. **Dependency Verification (`src/daemon.rs`):**
   * Implement a `check_dependencies()` function utilizing `std::process::Command` to run `which libinput-gestures` and `which ydotool`.
   * Return a Result or boolean flag representing system readiness.

2. **Service Lifecycle Methods (`src/daemon.rs`):**
   * Write wrapper functions to execute `systemctl --user restart libinput-gestures.service`.
   * Bind this method to run automatically upon a successful file write from `src/writer.rs`.

3. **Dry-Run Debug Mode (Optional but Recommended):**
   * Implement a configuration flag to route generated `ydotool` commands to `stdout` rather than system execution during active development to prevent input lockups.

---

## Phase 4: Main Configuration Interface (Standalone UI)
**Goal:** Build the primary desktop application window using `libcosmic` (Iced framework).

1. **Initialize the Layout (`src/main_window/mod.rs`):**
   * Construct the main `cosmic::Application` view.
   * Implement a split-pane layout utilizing `cosmic::widget::NavBar` on the left (filtering by `GestureType`) and `cosmic::widget::Scrollable` on the right.

2. **Build Gesture Cards (`src/main_window/components/card.rs`):**
   * Create a modular UI component mapping to the `GestureRule` struct.
   * Include visual data representations and functional 'Edit'/'Delete' toggle buttons.

3. **Implement the Context Drawer (`src/main_window/components/drawer.rs`):**
   * Build a `cosmic::widget::ContextDrawer` for adding new gestures.
   * Populate UI dropdowns strictly constrained to the variants in `src/models.rs` (Fingers, Direction, Type).

4. **Wire the Message Loop (`src/main_window/update.rs`):**
   * Connect UI interactions to Iced `Message` variants (e.g., `Message::SaveRule`).
   * Upon `SaveRule`, update the local UI state, invoke the Writer (Phase 2), and trigger the Daemon restart (Phase 3).

---

## Phase 5: Applet Panel Integration
**Goal:** Transform the template's default logic into the system tray controller.

1. **Design Applet Popover (`src/applet/view.rs`):**
   * Replace the boilerplate text with a header featuring a `cosmic::widget::Toggle` (Master Daemon Switch).
   * Add a `cosmic::widget::Button` labeled "Edit Configuration" to launch the main UI.

2. **Implement File Watching (`src/applet/watcher.rs`):**
   * Integrate the `notify` crate to silently monitor `~/.config/libinput-gestures.conf`.
   * When a file modification is detected (e.g., from the main window), trigger a local state reload within the applet to keep the UI in sync.

3. **Process Spawning (`src/applet/update.rs`):**
   * Bind the "Edit Configuration" button to spawn the standalone configuration binary built in Phase 4 using `std::process::Command::new("cosmic-gesture-manager").spawn()`.

---

## Phase 6: Packaging Configuration
**Goal:** Finalize metadata for `.deb` package generation.

1. **Update Build Configurations (`Cargo.toml`):**
   * Ensure `[package.metadata.deb]` is correctly defined.
   * Verify installation paths mapping the binary to `/usr/bin/`, the `.desktop` file to `/usr/share/applications/`, and the applet descriptor to `/usr/share/cosmic/applets/`.

2. **Final Agent Handoff:**
   * Once code is fully generated and compiling successfully via `just build-release`, pause execution and prompt the human operator to run `cargo deb` and test the installation manually.