// SPDX-License-Identifier: GPL-3.0-or-later

//! Linux host notes: winit selects Wayland when available and X11 otherwise.

/// Human-readable backend description for diagnostics.
#[must_use]
pub const fn backend_label() -> &'static str {
    "linux/winit (Wayland or X11)"
}
