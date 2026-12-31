// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome geometry data model.

use corvnox_skins::{AccentPosition, SkinDefinition};

/// Client-side titlebar height in logical pixels (fallback for non-skin use).
pub const TITLEBAR_HEIGHT: u32 = 32;

/// Scaled geometry used to inset terminal panes and draw chrome modules.
///
/// Holds the resolved active [`SkinDefinition`] (built-in or custom), so the
/// struct is cloned rather than copied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChromeGeometry {
    /// Client-side titlebar height in physical pixels (0 unless custom mode).
    pub titlebar_height: u32,
    /// Tab strip height in physical pixels.
    pub tab_bar_height: u32,
    /// Menu bar height in physical pixels (above the titlebar).
    pub menu_bar_height: u32,
    /// Bottom status bar height in physical pixels.
    pub status_bar_height: u32,
    /// Left sidebar width in physical pixels.
    pub sidebar_width: u32,
    /// Gap around panes in physical pixels.
    pub pane_gap: u32,
    /// Inactive pane border in physical pixels.
    pub pane_border: u32,
    /// Active pane/focus border in physical pixels.
    pub focus_border: u32,
    /// Whether the accent focus ring/glow is painted around the active pane.
    pub focus_ring: bool,
    /// Tab slot max width in physical pixels.
    pub tab_width: u32,
    /// Resolved active skin definition used for this geometry.
    pub skin: SkinDefinition,
    /// Optional active-tab indicator override from `[ui].tab_indicator`.
    pub tab_indicator: Option<AccentPosition>,
}
