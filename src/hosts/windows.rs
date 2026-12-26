// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows host skeleton.
//!
//! **Status: skeleton, not implemented.** `hosts/mod.rs` compiles this module
//! only under `cfg(target_os = "windows")`; Linux builds never see it. The
//! shared event loop, wgpu presentation and terminal wiring stay in
//! `crate::app`, `crate::gpu` and `crate::session_bridge`. The native
//! integration below and the `corvnox-platform` `windows` skeleton are
//! planned, not wired.
//!
//! ## Planned responsibilities
//!
//! - **Chrome**: Win32 native chrome on top of the winit window: custom or
//!   extended titlebar, caption buttons, non-client hit testing, Snap Layouts,
//!   DWM dark-mode attribute, system menu and taskbar integration. Tabs remain
//!   drawn by `crate::ui`.
//! - **IME**: IMM32/TSF composition lifecycle (`WM_IME_*`), candidate-window
//!   placement relative to the focused cursor cell, and UTF-16 to UTF-8 commit
//!   conversion feeding the existing `WindowEvent::Ime` path in `crate::app`
//!   and `crate::session_bridge::send_ime_commit`.
//! - **DPI**: PerMonitorV2 awareness (declared in
//!   `packaging/windows/window.manifest`), `WM_DPICHANGED` suggested-rect
//!   handling and logical-to-physical conversion for chrome metrics, glyphs,
//!   cursor and the wgpu surface.
//! - **Accessibility**: UI Automation providers for panes and tabs, exposing
//!   names, focus, selection and text patterns to screen readers.
//! - **Clipboard**: Win32/OLE Unicode and rich clipboard formats behind
//!   `crate::clipboard`, with busy-clipboard retries; the shared code
//!   currently uses `arboard`.
//! - **PTY**: ConPTY backend through the planned `platform::windows` skeleton
//!   (`CreatePseudoConsole`/`ResizePseudoConsole`), replacing the Unix backend
//!   without changing `crate::session_bridge`.
//! - **Packaging**: side-by-side application manifest
//!   (`packaging/windows/window.manifest`) and MSIX template
//!   (`packaging/windows/AppxManifest.xml.in`); see
//!   `packaging/windows/README.md`. Neither file is embedded or packaged by
//!   the current build.

/// Human-readable platform label for diagnostics.
#[must_use]
pub const fn backend_label() -> &'static str {
    "windows (skeleton)"
}

/// Planned Windows host responsibilities, exposed for diagnostics.
///
/// Every entry describes future work; none of it is implemented yet.
pub const PLANNED_RESPONSIBILITIES: &[&str] = &[
    "chrome: Win32 titlebar, caption buttons, Snap Layouts, DWM dark mode",
    "ime: IMM32/TSF composition, candidate placement, UTF-16 to UTF-8 commits",
    "dpi: PerMonitorV2 awareness and WM_DPICHANGED surface scaling",
    "accessibility: UI Automation providers for panes and tabs",
    "clipboard: Win32/OLE text and rich formats with retry handling",
    "pty: ConPTY backend through the platform::windows skeleton",
    "packaging: manifest and MSIX template under packaging/windows (not wired)",
];
