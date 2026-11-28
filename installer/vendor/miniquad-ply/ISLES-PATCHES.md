# Local window sizing fixes

Based on crates.io miniquad-ply 0.4.8 (https://crates.io/crates/miniquad-ply/0.4.8), with its MIT and Apache licenses retained.

- X11: scale initial client size and fixed-size hints by Xft.dpi; update equal minimum/maximum hints on application-requested resizing. Reject invalid DPI values. Read the live RESOURCE_MANAGER property and react to root-property notifications to rescale without restarting. Return an error for an unavailable display so fallback works.
- Windows: scale initial client size by the existing system DPI factor. The existing non-resizable style disables edge resizing/maximize. Per-monitor awareness and WM_DPICHANGED update the scale and apply the suggested destination rectangle.
- Wayland: apply equal minimum/maximum logical-size constraints, including libdecor; implement application-requested resizing and update the EGL buffer. Track output scale and surface enter/leave events, select the largest occupied-output buffer scale, resize the EGL buffer and notify rendering before drawing. Remove unplugged outputs from scale selection. Fractional desktop scales use the compositor’s integer buffer scale and resampling. Compositor-owned background dragging uses the pointer serial and releases the UI’s held-button state.
- Build hygiene: gate the Android-only display helper and replace the X11 clipboard mutable static with a mutex, keeping this path dependency warning-free on Linux.

The installer keeps its 640 × 288 logical layout, expanding itself to 323 logical pixels high for messages. Window managers that deliberately override client sizing constraints can still force a size.
