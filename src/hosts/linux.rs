// SPDX-License-Identifier: GPL-3.0-or-later

//! Linux host notes: winit selects Wayland when available and X11 otherwise.

use corvnox_platform::window_material::{
    MaterialRequest, MaterialResolution, PlatformInfo, apply_material,
};
use winit::window::Window;

/// Human-readable backend description for diagnostics.
#[must_use]
pub const fn backend_label() -> &'static str {
    "linux/winit (Wayland or X11)"
}

/// Resolves a window material on Linux.
///
/// Wayland compositors such as Hyprland and KWin own backdrop blur and expose
/// hints instead of a programmatic window-material API. Reduced transparency
/// has no portable Linux signal, so it is always reported as inactive; the
/// caller receives the pure resolution with a compositor hint and never fails
/// window creation.
pub fn apply_window_material(
    _window: &Window,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    apply_material(0, request, platform)
}
