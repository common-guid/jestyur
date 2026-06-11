# Action Payload Guide — COSMIC Gesture Manager

This guide covers how to create and configure action payloads for gesture triggers in the COSMIC Gesture Manager. Action payloads define what happens when a gesture is performed—they can execute shell commands or simulate keyboard input using `ydotool`.

---

## Table of Contents

1. [Overview](#overview)
2. [Action Payload Types](#action-payload-types)
3. [Shell Command Payloads](#shell-command-payloads)
4. [Keyboard Macro Payloads (ydotool)](#keyboard-macro-payloads-ydotool)
5. [Linux Key Codes Reference](#linux-key-codes-reference)
6. [Common Examples](#common-examples)
7. [Troubleshooting](#troubleshooting)

---

## Overview

When you create a gesture rule in COSMIC Gesture Manager, you specify an **action payload**—the command that executes when the gesture is detected.

The action payload is automatically classified into one of two types:
- **Shell Command**: A generic command executed in your shell
- **Keyboard Macro**: A simulated keyboard input using `ydotool`

The system detects the payload type automatically:
- If the payload starts with `ydotool key `, it's classified as a `KeyboardMacro`
- Otherwise, it's classified as a `Command`

Both types are stored in `~/.config/libinput-gestures.conf`.

---

## Action Payload Types

### Shell Command

A shell command payload executes arbitrary shell commands. It can call any program, script, or application available in your PATH.

**Format:**
```
<shell-command-here>
```

**Examples:**
```
notify-send "Gesture detected!"
firefox
gnome-control-center display
xdotool search --name "Firefox" windowactivate
bash ~/.config/gesture-scripts/custom-action.sh
```

**Supported in gestures:**
```
gesture swipe left 3 firefox                          # Opens Firefox
gesture pinch out 4 notify-send "Pinch zoomed out"   # Shows notification
```

### Keyboard Macro (ydotool)

A keyboard macro payload simulates keyboard input using Linux event codes. This allows you to trigger keyboard shortcuts without relying on shell commands.

**Format:**
```
ydotool key <keycode>:<state> <keycode>:<state> ...
```

Where:
- `<keycode>` = Linux input event code (numeric, from `/usr/include/linux/input-event-codes.h`)
- `<state>` = `1` for key down (press), `0` for key up (release)

**Examples:**
```
ydotool key 56:1 105:1 105:0 56:0                    # Alt+Left (Firefox back)
ydotool key 29:1 30:1 30:0 29:0                      # Ctrl+A (select all)
ydotool key 62:1 62:0                                # Alt+F4 (close window)
```

---

## Shell Command Payloads

Shell commands give you the most flexibility. Any command that works in your terminal can be used as a gesture action.

### Basic Command Examples

**Open Applications:**
```
gesture swipe up 3 firefox              # Open Firefox
gesture swipe down 3 nautilus           # Open file manager
gesture swipe right 3 code              # Open VS Code
```

**Send Notifications:**
```
gesture swipe up 4 notify-send "Hello" "You swiped up!"
```

**Control System Settings:**
```
gesture pinch in 4 gnome-control-center display      # Open display settings
gesture pinch out 4 gnome-control-center sound       # Open sound settings
```

**Run Scripts:**
```
gesture swipe left 3 bash ~/.config/gesture-scripts/my-script.sh
gesture swipe up 3 python3 /home/user/automations/gesture_handler.py
```

**Media Control:**
```
gesture swipe right 4 playerctl play-pause
gesture swipe left 4 playerctl previous
```

### Advanced Shell Command Examples

**Multi-command Sequences (using shell operators):**
```
# Chain multiple commands with semicolons or &&
gesture swipe up 3 notify-send "Starting..." && firefox && sleep 2

# Use conditionals
gesture swipe down 3 if pgrep firefox > /dev/null; then pkill firefox; else firefox; fi

# Redirect output
gesture swipe left 3 bash -c 'echo "Gesture triggered" >> ~/.gesture_log.txt'
```

**Environment Variables:**
```
# Access user's home directory
gesture swipe up 3 notify-send "Home: $HOME"

# Use custom logic
gesture swipe right 3 bash -c 'if [ -f ~/.gesture_config ]; then source ~/.gesture_config; fi'
```

**Window Management (with xdotool):**
```
# Activate Firefox window
gesture swipe left 3 xdotool search --name "Firefox" windowactivate

# Close active window
gesture swipe down 3 xdotool getactivewindow windowkill

# Resize window
gesture swipe up 3 xdotool getactivewindow windowsize 800 600
```

---

## Keyboard Macro Payloads (ydotool)

Keyboard macros simulate keypresses using `ydotool`, a generic input automation tool for Linux. This is useful for triggering keyboard shortcuts without relying on X11 or Wayland-specific methods.

### Understanding ydotool Key Syntax

The `ydotool key` command uses **Linux input event codes**, not key names. This makes it work across all keyboard layouts.

**Basic Syntax:**
```
ydotool key CODE1:STATE CODE2:STATE CODE3:STATE ...
```

**Example Breakdown:**
```
ydotool key 56:1 105:1 105:0 56:0

56:1   → Press Alt (KEY_LEFTALT)
105:1  → Press Left Arrow (KEY_LEFT)
105:0  → Release Left Arrow
56:0   → Release Alt
```

This sequence simulates **Alt+Left Arrow**, which navigates back in Firefox.

### Key Press State Values

- **`:1`** = Key down (press)
- **`:0`** = Key up (release)

**Proper Sequencing:**
1. Press modifiers (Ctrl, Shift, Alt, Meta) with `:1`
2. Press the main key with `:1`
3. Release the main key with `:0`
4. Release modifiers with `:0`

**Correct Example (Ctrl+C):**
```
ydotool key 29:1 46:1 46:0 29:0
│         │   │   │   │   │   └─ Release Ctrl
│         │   │   │   │   └───── Release C
│         │   │   │   └───────── Press C
│         │   │   └───────────── Press Ctrl
│         │   └───────────────── Ctrl code
│         └───────────────────── Alt code
└──────────────────────────────── Command
```

---

## Linux Key Codes Reference

Key codes are defined in `/usr/include/linux/input-event-codes.h`. Here's a quick reference of commonly-used codes:

### Modifier Keys

| Key Name | Code | Example |
|----------|------|---------|
| KEY_LEFTCTRL | 29 | Ctrl |
| KEY_RIGHTCTRL | 97 | Right Ctrl |
| KEY_LEFTSHIFT | 42 | Shift |
| KEY_RIGHTSHIFT | 54 | Right Shift |
| KEY_LEFTALT | 56 | Alt |
| KEY_RIGHTALT | 100 | Right Alt |
| KEY_LEFTMETA | 125 | Super/Windows |
| KEY_RIGHTMETA | 126 | Right Super |

### Navigation Keys

| Key Name | Code | Example |
|----------|------|---------|
| KEY_UP | 103 | ↑ |
| KEY_DOWN | 108 | ↓ |
| KEY_LEFT | 105 | ← |
| KEY_RIGHT | 106 | → |
| KEY_HOME | 102 | Home |
| KEY_END | 107 | End |
| KEY_PAGEUP | 104 | Page Up |
| KEY_PAGEDOWN | 109 | Page Down |

### Function Keys

| Key Name | Code | Range |
|----------|------|-------|
| KEY_F1 | 59 | F1–F12 are 59–70 |
| KEY_F2 | 60 | |
| KEY_F3 | 61 | |
| KEY_F4 | 62 | |
| KEY_F5 | 63 | |
| KEY_F6 | 64 | |
| KEY_F7 | 65 | |
| KEY_F8 | 66 | |
| KEY_F9 | 67 | |
| KEY_F10 | 68 | |
| KEY_F11 | 87 | |
| KEY_F12 | 88 | |

### Character Keys (US Layout)

| Key Name | Code | Character |
|----------|------|-----------|
| KEY_A–KEY_Z | 30–55 | A–Z |
| KEY_0–KEY_9 | 11–2 | 0–9 |
| KEY_SPACE | 57 | Space |
| KEY_ENTER | 28 | Return |
| KEY_TAB | 15 | Tab |
| KEY_BACKSPACE | 14 | Backspace |
| KEY_DELETE | 111 | Delete |
| KEY_INSERT | 110 | Insert |

### Special Keys

| Key Name | Code | Purpose |
|----------|------|---------|
| KEY_BACK | 158 | AC Back (browser) |
| KEY_FORWARD | 159 | AC Forward (browser) |
| KEY_REFRESH | 173 | AC Refresh |
| KEY_ESCAPE | 1 | Esc |
| KEY_PAUSE | 119 | Pause |
| KEY_CAPSLOCK | 58 | Caps Lock |
| KEY_NUMLOCK | 69 | Num Lock |
| KEY_SCROLLLOCK | 70 | Scroll Lock |

### Finding Key Codes for Your Keyboard

If you need to find the exact keycode for a specific key on your keyboard:

**Option 1: Using `libinput record`**
```bash
sudo libinput record
# Select your keyboard from the list, then press keys to see their codes
```

**Option 2: Using `showkey` (for TTY)**
```bash
sudo showkey
# Press the key; it shows the keycode
```

**Option 3: Check the Linux kernel header directly**
```bash
cat /usr/include/linux/input-event-codes.h | grep KEY_
# Look for the KEY_ name you need
```

---

## Common Examples

### Browser Navigation

**Firefox Back (Alt+Left):**
```
gesture swipe left 3 ydotool key 56:1 105:1 105:0 56:0
```

**Firefox Forward (Alt+Right):**
```
gesture swipe right 3 ydotool key 56:1 106:1 106:0 56:0
```

**Firefox Reload (Ctrl+R):**
```
gesture swipe up 3 ydotool key 29:1 19:1 19:0 29:0
```

**Firefox Full Screen (F11):**
```
gesture swipe down 3 ydotool key 87:1 87:0
```

**Open New Tab (Ctrl+T):**
```
gesture pinch out 4 ydotool key 29:1 20:1 20:0 29:0
```

### Text Editing

**Select All (Ctrl+A):**
```
gesture swipe up 4 ydotool key 29:1 30:1 30:0 29:0
```

**Copy (Ctrl+C):**
```
gesture swipe right 4 ydotool key 29:1 46:1 46:0 29:0
```

**Paste (Ctrl+V):**
```
gesture swipe left 4 ydotool key 29:1 47:1 47:0 29:0
```

**Undo (Ctrl+Z):**
```
gesture swipe down 4 ydotool key 29:1 44:1 44:0 29:0
```

**Redo (Ctrl+Shift+Z):**
```
gesture pinch in 4 ydotool key 29:1 42:1 44:1 44:0 42:0 29:0
```

### System Actions

**Take Screenshot:**
```
gesture swipe up 3 bash -c 'gnome-screenshot -i'
```

**Take Screenshot to File:**
```
gesture swipe down 3 bash -c 'gnome-screenshot -f ~/Pictures/screenshot_$(date +%s).png'
```

**Lock Screen:**
```
gesture pinch in 3 loginctl lock-session
```

**Sleep:**
```
gesture swipe left 3 systemctl suspend
```

**Shutdown:**
```
gesture swipe right 3 bash -c 'notify-send "Shutting down..."; sleep 2; systemctl poweroff'
```

### Application Control

**Close Current Window (Alt+F4):**
```
gesture swipe down 3 ydotool key 56:1 62:1 62:0 56:0
```

**Switch Windows (Alt+Tab):**
```
gesture swipe left 3 ydotool key 56:1 15:1 15:0 56:0
```

**Toggle Fullscreen (F11):**
```
gesture pinch in 3 ydotool key 87:1 87:0
```

**Volume Control (using amixer):**
```
gesture swipe up 3 amixer set Master 5%+
gesture swipe down 3 amixer set Master 5%-
```

**Brightness Control (using brightnessctl):**
```
gesture swipe right 3 brightnessctl set 10%+
gesture swipe left 3 brightnessctl set 10%-
```

### Combination: Shell Command + Notification

**Open Application with Feedback:**
```
gesture swipe up 3 bash -c 'notify-send "Opening Firefox..." && firefox &'
```

**Run Script and Show Result:**
```
gesture swipe down 3 bash -c 'RESULT=$(date); notify-send "Current Time" "$RESULT"'
```

---

## Troubleshooting

### Gesture Triggers But Action Doesn't Execute

**Check 1: Configuration Syntax**
```bash
# Verify your config file is valid
grep "gesture" ~/.config/libinput-gestures.conf
```

**Check 2: Daemon Status**
```bash
# Ensure the daemon is running
systemctl --user status libinput-gestures.service

# Restart the daemon if needed
systemctl --user restart libinput-gestures.service
```

**Check 3: ydotool Service**
```bash
# Verify ydotoold (daemon) is running
systemctl --user status ydotoold.service

# If not running, start it
systemctl --user start ydotoold.service
```

**Check 4: Command Exists**
```bash
# For shell commands, verify they're in PATH
which firefox  # Should return /usr/bin/firefox or similar
which ydotool  # Should return /usr/bin/ydotool
```

### ydotool Key Presses Not Working

**Problem: Keys are pressed but nothing happens**

**Solution 1: Check Input Event Codes**
```bash
# Verify the keycodes are correct
cat /usr/include/linux/input-event-codes.h | grep KEY_LEFT
# Look for: #define KEY_LEFT 105
```

**Solution 2: Ensure Proper Sequence**
```
# Wrong:
ydotool key 56:1 105:1 56:0 105:0  # Released Alt before key

# Correct:
ydotool key 56:1 105:1 105:0 56:0  # Released key, then Alt
```

**Solution 3: Check Keyboard Layout**
```bash
# If you're using a non-US layout, keycodes might differ
# Use libinput to find your layout's codes
sudo libinput record
```

### Application Doesn't Open from Gesture

**Problem: Gesture triggers but application fails to open**

**Solution 1: Use Full Path**
```
# Wrong (if not in PATH):
gesture swipe up 3 my-custom-app

# Correct:
gesture swipe up 3 /usr/local/bin/my-custom-app
```

**Solution 2: Launch in Background**
```
# Proper syntax for long-running apps:
gesture swipe up 3 bash -c 'firefox &'
```

**Solution 3: Verify Installation**
```bash
which firefox  # Check if installed
dpkg -l | grep firefox  # Check package status
```

### Test Your Payloads Manually

Before adding to gestures, test payloads directly:

**Test Shell Command:**
```bash
notify-send "Test" "Hello World"
```

**Test ydotool:**
```bash
# Make sure ydotoold is running first
systemctl --user status ydotoold.service

# Test a simple keypress
ydotool key 56:1 105:1 105:0 56:0  # Alt+Left
```

---

## Best Practices

1. **Start Simple**: Begin with straightforward shell commands, then graduate to complex ones.

2. **Use Notifications for Feedback**: Add `notify-send` to confirm gestures are working:
   ```
   gesture swipe up 3 bash -c 'notify-send "Swiped up"; firefox &'
   ```

3. **Test in Dry-Run Mode**: Before deploying:
   ```bash
   COSMIC_GESTURE_MANAGER_DRY_RUN=1 cosmic-gesture-manager
   ```

4. **Keep Keycodes Consistent**: Document your commonly-used keycodes for easy reference:
   ```
   # My common keycodes:
   # Alt: 56, Ctrl: 29, Shift: 42, Meta: 125
   # Left: 105, Right: 106, Up: 103, Down: 108
   ```

5. **Avoid Conflicting Gestures**: Ensure your custom gestures don't conflict with COSMIC's built-in 4-finger gestures. Use 3-finger gestures when possible.

6. **Use Scripts for Complex Logic**: For elaborate actions, create shell scripts and call them:
   ```
   gesture swipe left 3 bash ~/.config/gesture-scripts/complex-action.sh
   ```

7. **Log Gesture Events**: Add logging to debug:
   ```
   gesture swipe up 3 bash -c 'echo "Swipe up at $(date)" >> ~/.gesture_log.txt; firefox &'
   ```

---

## References

- **Linux Input Event Codes**: `/usr/include/linux/input-event-codes.h`
- **ydotool Documentation**: `man ydotool` or `ydotool --help`
- **libinput-gestures**: `man libinput-gestures`
- **COSMIC Gesture Manager Spec**: See `spec.md` in this repository

