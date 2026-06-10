# COSMIC Gesture Manager — Technical Specification (`spec.md`)

## 1. Project Overview

**Application Name:** COSMIC Gesture Manager
**Environment:** Pop!_OS 24.04 (COSMIC Epoch) / Wayland
**Architecture:** Model-View-Update (MVU) via `libcosmic` / Iced
**Core Function:** A graphical frontend and daemon manager for mapping custom multi-touch trackpad gestures via `libinput-gestures` and executing them via virtual key mapping or shell commands.

---

## 2. System Architecture & Tech Stack

### 2.1 Dependencies

* **GUI Framework:** `libcosmic` (Rust / Iced)
* **Gesture Engine (Backend):** `libinput-gestures`
* **Input Translation:** `ydotool` (for keyboard macro translation)
* **System Controls:** `systemd` (user-level daemon management)

### 2.2 Component Roles

1. **Panel Applet (`cosmic-panel-applet`):** Runs in the COSMIC panel. Provides status indicators, live gesture logs, and a quick-toggle switch.
2. **Configuration Window:** Standalone application binary for CRUD (Create, Read, Update, Delete) operations on gesture mappings.
3. **Daemon Controller:** Rust sub-module executing `systemctl --user` commands to sync the `libinput-gestures` service with UI state.

---

## 3. Data Models & File Operations

### 3.1 Configuration File Parsing

The application reads and writes exclusively to `~/.config/libinput-gestures.conf`.

**Syntax Mapping:**

* Lines starting with `#` are preserved as comments.
* Rule lines follow the format: `gesture <action> <fingers> <direction> <command>`
* Example: `gesture swipe up 3 ydotool key 125:1 103:1 103:0 125:0`

**Rust Domain Model:**

```rust
pub enum GestureType {
    Swipe,
    Pinch,
}

pub enum Direction {
    Up, Down, Left, Right, In, Out
}

pub enum ActionPayload {
    KeyboardMacro(String),
    Command(String),
}

pub struct GestureRule {
    pub id: String,          // UUID generated internally for UI tracking
    pub g_type: GestureType,
    pub fingers: u8,         // Constrained to 3 or 4
    pub direction: Direction,
    pub payload: ActionPayload,
    pub enabled: bool,       // If false, rule is commented out in .conf
}

```

---

## 4. Feature Specifications

### 4.1 Dependency Verification (No Bundling)

Upon launch, the application must perform a dependency check.

* **Check 1:** `which libinput-gestures`
* **Check 2:** `which ydotool`
* **Check 3:** Verify user is in the `input` group (`groups $USER | grep input`).

**Failure State UI:** If any check fails, the Applet Popover and Main Window will lock out configuration controls and display a "Missing Requirements" view.

* The view will list missing packages and provide a copyable terminal string (e.g., `sudo apt install libinput-gestures ydotool && sudo usermod -aG input $USER`).

### 4.2 Daemon Lifecycle Management

State changes in the UI must immediately reflect in the backend service.

* **Master Toggle:** When toggled ON/OFF, execute `systemctl --user {start|stop} libinput-gestures.service`.
* **Save Rule:** When a new gesture is added or edited, the app writes to `libinput-gestures.conf`, then immediately executes `systemctl --user restart libinput-gestures.service`.

### 4.3 Input Capture & Macro Translation

When a user selects "Keyboard Shortcut" for an action payload:

1. The UI enters a "listening" state.
2. The app intercepts the `winit` / `iced` keyboard event.
3. The captured key chord (e.g., `Super + Up`) is mapped to Linux event codes.
4. The output is formatted as a `ydotool key` command string (e.g., `ydotool key 125:1 103:1 103:0 125:0` where `1` is keydown, `0` is keyup).

---

## 5. Interface Layout (libcosmic)

### 5.1 Applet Popover

* **Root:** `cosmic::applet::Applet`
* **Header:** Title + Master `cosmic::widget::Toggle`
* **Body:** `cosmic::widget::Column` showing the 3 most recently executed commands read from the `libinput-gestures` systemd journal log.
* **Footer:** `cosmic::widget::Button` -> "Edit Configuration..." (spawns main window).

### 5.2 Main Application Window

* **Root:** `cosmic::Application`
* **Layout:** Split-pane navigation.
	* **Left Pane:** `cosmic::widget::NavBar` filtering `GestureRule` vectors by `GestureType`.
	* **Right Pane:** `cosmic::widget::Scrollable` list of active gesture cards.
* **Context Drawer:** `cosmic::widget::ContextDrawer` sliding in from the right edge triggered by the "Add Gesture" button. Contains dropdowns for `GestureType`, `Direction`, and `Fingers`.

### 5.3 Comp-Layer Protection (Conflict Resolution)

If `Fingers == 4` is selected in the Context Drawer, a `cosmic::widget::Banner` (Type: Warning) must render below the input fields:

> *"Warning: COSMIC uses 4-finger gestures natively. Overriding them here may cause both actions to execute simultaneously."*

---

## 6. Packaging & Deployment

* **Format:** Native Debian package (`.deb`).
* **Build System:** `cargo-deb`.
* **Installation Path:**
	* Binaries: `/usr/bin/cosmic-gesture-manager`
	* Applet Descriptor: `/usr/share/cosmic/applets/`
	* Desktop Entry: `/usr/share/applications/com.system76.CosmicGestureManager.desktop`
* **Sandboxing:** Explicitly bypassed. The application runs native to allow read/write access to `~/.config/` and execution of `systemctl` commands without Flatpak portal restrictions.