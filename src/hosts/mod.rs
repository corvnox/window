// SPDX-License-Identifier: GPL-3.0-or-later

//! OS-specific host integration modules.
//!
//! Linux uses winit (Wayland first, X11 fallback) directly. macOS and Windows
//! contain structural skeletons for future native chrome/IME/packaging work;
//! shared window logic remains in `crate::app`. Window material resolution is
//! routed through these modules so OS handle extraction stays out of `app`.

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

mod material;

pub use material::{apply_window_material, platform_info};
