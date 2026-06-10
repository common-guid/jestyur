## 1. The Expected User Journey (UX Flow)

### Scenario A: First-Time Setup & Permission Onboarding

1. The user installs the app. A trackpad icon appears in their COSMIC panel.
2. Clicking the icon opens the Popover. A stylized warning block states: *"Input permissions required to read trackpad gestures."*
3. The user clicks a **"Grant Permissions"** button, which triggers a native COSMIC authentication dialog (`polkit`) to add them to the `input` group.
4. The applet prompts a single-click desktop session restart/reload, and the background daemon immediately goes active.

### Scenario B: Adding a "3-Finger Swipe Up to Maximize" Gesture

1. The user opens the Applet Popover and clicks **"Configure Gestures"** to open the main window.
2. They click the **"Add Gesture"** button in the header. A context drawer slides smoothly out from the right side of the window.
3. In the drawer, they select **3 Fingers**, choose **Swipe**, and click the **Up Arrow** in a directional matrix.
4. Under "Action", they select **Keyboard Shortcut**, click a "Record" box, and physically press `Super + Up` on their keyboard. The app automatically maps this macro to a clean `ydotool` equivalent behind the scenes.
5. They hit **Save**. The drawer vanishes, a toast notification confirms the change, and the gesture instantly works.

---

## 2. Textual Wireframes & Design Layouts

These wireframes utilize native `libcosmic` design patterns: clean spacing, modular layout containers, flat design with soft radius edges (`8px` to `12px`), and clear systemic typography.

### Component 1: The Panel Applet Popover

This is what appears directly underneath the desktop panel when the user clicks the trackpad status icon.

```text
+-------------------------------------------------------+
|  [Trackpad Icon] COSMIC Gesture Manager     ( ) [X]   |
+-------------------------------------------------------+
|  Status: ACTIVE [=========================] (•) On/Off|
+-------------------------------------------------------+
|  Active Profile: [ Default Desktop    v ]             |
+-------------------------------------------------------+
|  Recent Triggers (Live Log):                          |
|  • 3-Finger Swipe Left  -> [Switch Workspace]  (1s ago)|
|  • 3-Finger Swipe Right -> [Switch Workspace]  (4s ago)|
+-------------------------------------------------------+
|  [ Edit Configuration... ]      [ Restart Daemon ]    |
+-------------------------------------------------------+

```

### Component 2: Main Configuration Window

This is the standalone window launched from either the applet or the system settings launcher. It implements a native split-pane navigation pattern.

```text
+---------------------------------------------------------------------------------------+
| [=] Gesture Manager                                                      [ _ ] [ ▢ ] [ X ] |
+---------------------------------------------------------------------------------------+
|  SEARCH GESTURES... [Q]  |  [+] Add New Gesture                                      |
+--------------------------+------------------------------------------------------------+
|  Categories              |  Active Gestures (3)                                       |
|                          |                                                            |
|  [x] All Gestures        |  +------------------------------------------------------+  |
|  [ ] Swipe Rules         |  | [III] 3-Finger Swipe Up                     (•) On   |  |
|  [ ] Pinch Rules         |  | Action: Keyboard Macro (Super + Up Arrow)            |  |
|  [ ] Application Profiles|  | [ Edit ]                                   [ Delete ]|  |
|                          |  +------------------------------------------------------+  |
|  System Settings         |                                                            |
|                          |  +------------------------------------------------------+  |
|  [ ] Profile Manager     |  | [III] 3-Finger Swipe Down                   (•) On   |  |
|  [ ] Core Engine Logs    |  | Action: Run Command (cosmic-terminal)                |  |
|                          |  | [ Edit ]                                   [ Delete ]|  |
|                          |  +------------------------------------------------------+  |
|                          |                                                            |
|                          |  +------------------------------------------------------+  |
|                          |  | [ >< ] 3-Finger Pinch In                    ( ) Off  |  |
|                          |  | Action: Media Control (Mute Audio Toggle)            |  |
|                          |  | [ Edit ]                                   [ Delete ]|  |
|                          |  +------------------------------------------------------+  |
+--------------------------+------------------------------------------------------------+
| Status: Engine Running   | Selected Profile: Default                                  |
+---------------------------------------------------------------------------------------+

```

### Component 3: The "Add Gesture" Context Drawer

When `[+] Add New Gesture` is selected, this drawer transitions horizontally into view over the right side of the main configuration viewport.

```text
                  +-----------------------------------------+
                  | NEW GESTURE                       [ X ] |
                  +-----------------------------------------+
                  | 1. CHOOSE INPUT INTERACTION             |
                  |                                         |
                  | Fingers:  ( ) 3 Fingers   ( ) 4 Fingers |
                  |                                         |
                  | Motion:   (*) Swipe       ( ) Pinch     |
                  |                                         |
                  | Direction:                              |
                  |              [  Up  ]                   |
                  |       [Left]          [Right]           |
                  |              [ Down ]                   |
                  +-----------------------------------------+
                  | 2. CHOOSE SYSTEM ACTION                 |
                  |                                         |
                  | Action Type: [ Keyboard Shortcut    v ] |
                  |                                         |
                  | Keystroke:   [ Press keys to bind...  ] |
                  |              (Captured: Super + Left)   |
                  +-----------------------------------------+
                  | [!] Note: Cosmic-Comp hardcodes 4-finger|
                  | gestures. Stick to 3-fingers to prevent |
                  | conflicting layout behavior.            |
                  +-----------------------------------------+
                  | [ Cancel ]                 [ Save Rule ]|
                  +-----------------------------------------+

```

---

## 3. Micro-Interactions & UX Details That Matter

To ensure this app matches System76's obsession with slick desktop interactions, we should implement three key UX details:

* **Live Logging Feedback:** In the Panel Applet Popover, adding a faint, text-based scroll of the last two triggered inputs (as seen in the wireframe) gives the user immediate visual confirmation that the background daemon successfully recognized their physical hand gesture.
* **The "Record" Shortcut State:** When binding an event to a shortcut macro, the button change to a focused amber or system accent color with text stating *"Listening..."*. It must capture complex key chords (like `Ctrl + Shift + Alt + T`) and instantly convert them to `ydotool key` scan codes.
* **Smart Validation:** If a user configures a 4-finger swipe, the save button remains clickable, but a soft warning banner renders in the drawer indicating that `cosmic-comp` owns this event namespace and both actions will run simultaneously.
