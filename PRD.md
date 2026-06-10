# Product Requirements Document (PRD)

## Project: COSMIC Gesture Manager (COSMIC Input Applet)

---
## 1. Executive Summary & Target Goal

### Problem Statement

The new COSMIC desktop environment for Pop!_OS 24.04 runs on Wayland, which natively limits global input sniffing for security. While native 4-finger gestures are built directly into the compositor (`cosmic-comp`), users lack an accessible, graphical interface to customize alternative multi-touch interactions (such as 3-finger swipes, pinches, or custom macro executions) without rewriting or recompiling the desktop environment itself.

### Solution

Develop a native COSMIC application using the `libcosmic` toolkit (Rust / Iced framework) that acts as an elegant frontend configuration manager for the robust `libinput-gestures` backend utility. The application allows users to visually configure custom gestures, automatically managing configuration files and daemon states invisibly.

### Target Audience

Power users, developers, and desktop customization enthusiasts running Pop!_OS 24.04 LTS or any Linux distribution utilizing the COSMIC Epoch desktop.

---

## 2. Architecture & System Topology

The system operates using a decoupled **Frontend-Backend-Executor** architecture to manipulate input events cleanly without destabilizing the core Wayland display server.

| Component | Responsibility | Technology/Dependencies |
| --- | --- | --- |
| **User Interface** | Provides native COSMIC-styled configuration UI, validation engine, and service lifecycle controls. | Rust, `libcosmic`, `iced` |
| **Backend Daemon** | Runs silently as a systemd user-level background process; reads raw touchpad streams. | `libinput-gestures`, `libinput` |
| **Input Emulator** | Translates triggered actions into virtual hardware strokes for Wayland window compatibility. | `ydotool` (or native COSMIC IPC if available) |

---

## 3. Functional Requirements

### 3.1 Repository & Service Configuration Management

* **Configuration Syncing:** The application must parse `~/.config/libinput-gestures.conf` on startup and convert string syntax into strongly typed Rust structs.
* **State Preservation:** Saving changes within the UI must immediately rewrite the `.conf` file without truncating user-written comments when possible.
* **Service Control Lifecycle:** The UI must feature an asynchronous toggle to invoke `systemctl --user start|stop|restart libinput-gestures.service`.

### 3.2 Gesture Creation & Mapping Engine

* **Input Parameters:** Users must be able to select constraints strictly via UI dropdowns and toggles to eliminate syntax errors.
* **Action Routing:** The application must support mapping gestures to three target categories:
* **Predefined Presets:** Core audio control, brightness adjustments, workspace navigation.
* **Keyboard Simulations:** Single or chorded key combos executed through virtual kernel mapping (`ydotool`).
* **Custom Commands:** Arbitrary terminal string execution (e.g., launching an application or shell script).



### 3.3 Conflict Detection Matrix

* **Comp-Layer Protection:** The engine must maintain an internal static array mapping hardcoded gestures owned by `cosmic-comp` (such as default 4-finger workspace navigation).
* **Warning Delivery:** If a user attempts to map an input signature matching a native gesture, the interface must present a non-blocking warning modal explaining the potential for simultaneous triggers.

---

## 4. User Interface Specification (Mockup Definition)

The design strictly adopts the layout syntax specified by System76's `libcosmic` human interface guidelines, utilizing standard widgets to inherit systemic dark/light styling natively.

### View 1: Main Application Hub

* **Header Bar:** Displays application branding alongside an aligned Master Toggle switch indicating active background daemon status.
* **Primary Navigation Sidebar:** Divided cleanly into three operational views:
* Swipe Gestures
* Pinch Gestures
* System Preferences


* **Main Configuration Workspace:** A scrollable container rendering active gesture mappings as discrete, self-contained cards. Each card includes a directional arrow indicator, details of the assigned action, and a quick-delete icon button.

### View 2: "Add/Edit Gesture" Context Drawer

* Sliding interface presenting an input schema form:
* **Fingers Input:** Numerical selector constrained to limits of `3` or `4`.
* **Type Segment Selector:** Toggle selection between `Swipe` or `Pinch`.
* **Direction Grid Matrix:** Cardinal point icons mapping selection vectors (Up, Down, Left, Right, In, Out).
* **Action Payload Textfield:** Dynamic text insertion field containing the executable path or key macro string.



---

## 5. Non-Functional Requirements

* **Performance & Memory Footprint:** The application frontend must leverage Rust’s compile-time safety and zero-cost abstractions, keeping baseline memory utilization below 40MB RAM when open.
* **Security & Execution Constraints:** The application must run entirely within user privileges. If it detects that the user lacks membership in the Unix `input` group, it must spawn a stylized authentication prompt guiding them through group provisioning without crashing.
* **Extensibility Infrastructure:** The internal domain model configuration models must be serialized via `serde` to easily support future gesture engine migrations if upstream tools evolve.
