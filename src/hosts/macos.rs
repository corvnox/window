// SPDX-License-Identifier: GPL-3.0-or-later

//! macOS host skeleton.
//!
//! **Status: skeleton, not implemented.** `hosts/mod.rs` compiles this module
//! only under `cfg(target_os = "macos")`; Linux builds never see it. The
//! shared event loop, wgpu presentation and terminal wiring stay in
//! `crate::app`, `crate::gpu` and `crate::session_bridge`. The native
//! integration below and the `corvnox-platform` `macos` skeleton are planned,
//! not wired.
//!
//! ## Planned responsibilities
//!
//! - **Chrome**: AppKit/Cocoa window chrome on top of the winit window:
//!   transparent titlebar with traffic-light placement, native menu bar
//!   (Application, Edit, View, Window, Help), fullscreen transitions and
//!   window state restoration. Custom tabs stay in `crate::panes`/`crate::ui`
//!   so the native window tab bar stays disabled.
//! - **IME**: `NSTextInputClient` integration for marked text and candidate
//!   window placement, forwarding preedit and committed UTF-8 text into the
//!   same `WindowEvent::Ime` path handled by `crate::app` and
//!   `crate::session_bridge::send_ime_commit`.
//! - **Accessibility**: `NSAccessibility` tree mirroring panes and tabs
//!   (roles, labels, frames, focus/selection notifications) so VoiceOver can
//!   reach the active session.
//! - **Clipboard**: `NSPasteboard` text integration behind `crate::clipboard`
//!   (the shared code currently uses `arboard`), with `changeCount` filtering.
//! - **PTY**: reuse or specialize the `corvnox_platform` Unix PTY backend via
//!   the planned `platform::macos` BSD PTY skeleton; session wiring stays
//!   unchanged.
//! - **Packaging**: `.app` bundle assembled from
//!   `packaging/macos/Info.plist.in` (template) and the release binary at
//!   `Contents/MacOS/window`; see `packaging/macos/README.md`. The bundle is
//!   not produced by Cargo, and signing/notarization are not wired or
//!   executed by this repository.

use corvnox_platform::window_material::{
    MaterialRequest, MaterialResolution, PlatformInfo, apply_material,
};
use winit::window::Window;

/// Human-readable platform label for diagnostics.
#[must_use]
pub const fn backend_label() -> &'static str {
    "macos (skeleton)"
}

/// Resolves a window material on macOS.
///
/// The native AppKit vibrancy backend is still pending and ignores the window
/// handle, so a reserved handle `0` is passed and non-solid requests resolve to
/// an honest solid fallback with a reason.
pub fn apply_window_material(
    _window: &Window,
    request: MaterialRequest,
    platform: PlatformInfo,
) -> MaterialResolution {
    apply_material(0, request, platform)
}

/// Planned macOS host responsibilities, exposed for diagnostics.
///
/// Every entry describes future work; none of it is implemented yet.
pub const PLANNED_RESPONSIBILITIES: &[&str] = &[
    "chrome: AppKit titlebar, traffic lights, menu bar, fullscreen, state restoration",
    "ime: NSTextInputClient marked text and candidate window placement",
    "accessibility: NSAccessibility tree for panes, tabs, focus and selection",
    "clipboard: NSPasteboard text integration with changeCount filtering",
    "pty: macOS/BSD PTY backend through the platform::macos skeleton",
    "packaging: .app bundle from packaging/macos/Info.plist.in (not wired)",
];
