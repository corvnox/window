// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared window-material platform detection and dispatch.

use corvnox_platform::window_material::{
    MaterialRequest, MaterialResolution, PlatformInfo, current_platform_info,
};
use winit::window::Window;

/// Returns the detected window-material capabilities for the running host.
#[must_use]
pub fn platform_info() -> PlatformInfo {
    current_platform_info()
}

/// Resolves and applies a window material request through the OS adapter.
///
/// This never fails window creation: unsupported materials resolve to the
/// configured fallback with a reason and hint. Linux compositors own backdrop
/// blur and expose no portable reduced-transparency preference, so that signal
/// is reported as unavailable there.
#[must_use]
pub fn apply_window_material(window: &Window, request: MaterialRequest) -> MaterialResolution {
    let info = platform_info();
    #[cfg(target_os = "linux")]
    {
        super::linux::apply_window_material(window, request, info)
    }
    #[cfg(target_os = "windows")]
    {
        super::windows::apply_window_material(window, request, info)
    }
    #[cfg(target_os = "macos")]
    {
        super::macos::apply_window_material(window, request, info)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = window;
        corvnox_platform::window_material::apply_material(0, request, info)
    }
}
