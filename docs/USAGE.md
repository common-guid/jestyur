# User Guide

## 1) Launching
### Standalone configuration window
```sh
cosmic-gesture-manager
```

### COSMIC panel applet
```sh
cosmic-gesture-manager-applet
```

## 2) Configuring gestures
In the standalone app:
1. Select `Swipe` or `Pinch` in the left navigation.
2. Click **Add Gesture**.
3. Choose type, direction, and finger count (`3` or `4`).
4. Enter an action payload:
   - shell command, or
   - `ydotool key ...` macro.
5. Click **Save Rule**.

On successful save:
- The config file is written to `~/.config/libinput-gestures.conf`.
- The daemon is restarted via user systemd.

## 3) Applet controls
The applet popover provides:
- **Master Daemon Toggle**: starts/stops `libinput-gestures.service`.
- **Edit Configuration** button: opens the standalone app.
- Rule summary list (first few loaded rules).

The applet also watches config-file changes and reloads state automatically.

## 4) Runtime requirements checklist
- `libinput-gestures` installed and in PATH.
- `ydotool` installed and in PATH.
- `libinput-gestures.service` available as a user systemd service.

Helpful checks:
```sh
which libinput-gestures
which ydotool
systemctl --user status libinput-gestures.service
```

## 5) Troubleshooting
### Save succeeds but gestures do not trigger
- Check daemon status:
```sh
systemctl --user status libinput-gestures.service
```
- Restart daemon manually:
```sh
systemctl --user restart libinput-gestures.service
```

### Applet cannot open the config window
Ensure the standalone binary is installed or available in PATH:
```sh
which cosmic-gesture-manager
```

### Safe local debugging
Use dry-run mode to avoid real system command execution:
```sh
COSMIC_GESTURE_MANAGER_DRY_RUN=1 cosmic-gesture-manager
COSMIC_GESTURE_MANAGER_DRY_RUN=1 cosmic-gesture-manager-applet
```
