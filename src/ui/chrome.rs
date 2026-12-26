// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI-scaled chrome geometry for titlebar, menu bar, tab strip, status bar,
//! sidebar, pane borders and gaps.

use corvnox_skins::{SkinId, chrome_layout};

use crate::config::{TitlebarMode, UiConfig};
use crate::panes::Rect;

/// Client-side titlebar height in logical pixels (fallback for non-skin use).
pub const TITLEBAR_HEIGHT: u32 = 32;

/// Scaled geometry used to inset terminal panes and draw chrome modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// Tab slot max width in physical pixels.
    pub tab_width: u32,
    /// Active skin used for this geometry.
    pub skin: SkinId,
}

impl ChromeGeometry {
    /// Builds physical geometry from logical config, titlebar mode and scale.
    #[must_use]
    pub fn from_config(config: &UiConfig, titlebar: TitlebarMode, scale: f64) -> Self {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let px = |value: u32| (f64::from(value) * scale).round().max(0.0) as u32;
        let layout = chrome_layout(
            config.skin,
            config.resolved_modules(),
            titlebar.is_custom(),
            config.tab_bar_height,
            scale,
        );
        Self {
            titlebar_height: if titlebar.is_custom() {
                layout.titlebar_height.max(1)
            } else {
                0
            },
            tab_bar_height: layout.tab_bar_height,
            menu_bar_height: layout.menu_bar_height,
            status_bar_height: layout.status_bar_height,
            sidebar_width: layout.sidebar_width,
            pane_gap: px(config.pane_gap),
            pane_border: px(config.pane_border),
            focus_border: px(config.focus_border),
            tab_width: px(config.tab_width),
            skin: config.skin,
        }
    }

    /// Total chrome height above terminal content.
    #[must_use]
    pub const fn top_height(&self) -> u32 {
        self.menu_bar_height
            .saturating_add(self.titlebar_height)
            .saturating_add(self.tab_bar_height)
    }

    /// Menu bar rectangle at the very top (empty when detached).
    #[must_use]
    pub fn menu_bar_rect(&self, width: u32, height: u32) -> Rect {
        let h = self.menu_bar_height.min(height);
        Rect::new(0, 0, width, h)
    }

    /// Client-side titlebar rectangle, empty when not drawn.
    #[must_use]
    pub fn titlebar_rect(&self, width: u32, height: u32) -> Rect {
        let y = self.menu_bar_height.min(height);
        let h = self.titlebar_height.min(height.saturating_sub(y));
        Rect::new(0, y, width, h)
    }

    /// Tab strip rectangle below the menu bar and titlebar (height may be 0).
    #[must_use]
    pub fn tab_bar_rect(&self, width: u32, height: u32) -> Rect {
        let y = self
            .menu_bar_height
            .saturating_add(self.titlebar_height)
            .min(height);
        let h = self.tab_bar_height.min(height.saturating_sub(y));
        Rect::new(0, y, width, h)
    }

    /// Bottom status bar rectangle (empty when detached).
    #[must_use]
    pub fn status_bar_rect(&self, width: u32, height: u32) -> Rect {
        let h = self.status_bar_height.min(height);
        Rect::new(0, height.saturating_sub(h), width, h)
    }

    /// Left sidebar rectangle between top chrome and status bar.
    #[must_use]
    pub fn sidebar_rect(&self, width: u32, height: u32) -> Rect {
        let y = self.top_height().min(height);
        let bottom = height.saturating_sub(self.status_bar_height.min(height));
        let h = bottom.saturating_sub(y);
        let w = self.sidebar_width.min(width);
        Rect::new(0, y, w, h)
    }

    /// Content area below top chrome, right of the sidebar and above status.
    #[must_use]
    pub fn content_rect(&self, width: u32, height: u32) -> Rect {
        let x = self.sidebar_width.min(width);
        let y = self.top_height().min(height.saturating_sub(1));
        let bottom = height.saturating_sub(self.status_bar_height);
        let avail_w = width.saturating_sub(x).max(1);
        let avail_h = bottom.saturating_sub(y).max(1);
        Rect::new(x, y, avail_w, avail_h)
    }

    /// Insets a pane's outer layout rect by gap + border for its inner terminal.
    #[must_use]
    pub fn pane_inner_rect(&self, outer: Rect, active: bool) -> Rect {
        let border = if active {
            self.focus_border
        } else {
            self.pane_border
        };
        let inset = self.pane_gap.saturating_add(border);
        let x = outer.x.saturating_add(inset);
        let y = outer.y.saturating_add(inset);
        let w = outer.width.saturating_sub(inset.saturating_mul(2)).max(1);
        let h = outer.height.saturating_sub(inset.saturating_mul(2)).max(1);
        Rect::new(x, y, w, h)
    }

    /// Border thickness for a pane.
    #[must_use]
    pub const fn border_for(&self, active: bool) -> u32 {
        if active {
            self.focus_border
        } else {
            self.pane_border
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use corvnox_skins::ModuleId;

    #[test]
    fn content_and_pane_insets_scale() {
        let chrome = ChromeGeometry::from_config(&UiConfig::default(), TitlebarMode::Native, 2.0);
        assert_eq!(chrome.titlebar_height, 0);
        assert_eq!(chrome.tab_bar_height, 56);
        assert_eq!(chrome.menu_bar_height, 0);
        assert_eq!(chrome.status_bar_height, 0);
        assert_eq!(chrome.sidebar_width, 0);
        assert_eq!(chrome.pane_gap, 4);
        let content = chrome.content_rect(1000, 800);
        assert_eq!((content.y, content.height), (56, 744));
        let tab_bar = chrome.tab_bar_rect(1000, 800);
        assert_eq!((tab_bar.y, tab_bar.height), (0, 56));
        let inner = chrome.pane_inner_rect(Rect::new(0, 56, 400, 300), true);
        assert_eq!((inner.x, inner.y), (8, 64));
        assert_eq!((inner.width, inner.height), (384, 284));
        let small = chrome.pane_inner_rect(Rect::new(0, 56, 1, 1), false);
        assert_eq!((small.width, small.height), (1, 1));
    }

    #[test]
    fn custom_titlebar_shifts_tab_strip_and_content() {
        let chrome = ChromeGeometry::from_config(&UiConfig::default(), TitlebarMode::Custom, 2.0);
        assert_eq!(chrome.titlebar_height, 64);
        assert_eq!(chrome.top_height(), 120);
        let titlebar = chrome.titlebar_rect(800, 600);
        assert_eq!(
            (titlebar.x, titlebar.y, titlebar.width, titlebar.height),
            (0, 0, 800, 64)
        );
        let tab_bar = chrome.tab_bar_rect(800, 600);
        assert_eq!((tab_bar.y, tab_bar.height), (64, 56));
        let content = chrome.content_rect(800, 600);
        assert_eq!((content.y, content.height), (120, 480));
        // Short windows clamp rather than underflow the content area.
        let tiny = chrome.content_rect(10, 1);
        assert_eq!((tiny.y, tiny.height), (0, 1));
        assert_eq!(chrome.tab_bar_rect(10, 1).height, 0);
    }

    #[test]
    fn hidden_mode_has_no_titlebar_but_keeps_tab_strip() {
        let chrome = ChromeGeometry::from_config(&UiConfig::default(), TitlebarMode::Hidden, 1.0);
        assert_eq!(chrome.titlebar_height, 0);
        assert_eq!(chrome.tab_bar_height, 28);
        assert_eq!(chrome.tab_bar_rect(640, 480).y, 0);
        assert_eq!(chrome.content_rect(640, 480).y, 28);
    }

    #[test]
    fn attached_menu_status_and_sidebar_modules_shrink_content() {
        let mut config = UiConfig::default();
        config.set_module(ModuleId::MenuBar, true);
        config.set_module(ModuleId::StatusBar, true);
        config.set_module(ModuleId::Sidebar, true);
        let chrome = ChromeGeometry::from_config(&config, TitlebarMode::Custom, 1.0);
        assert_eq!(chrome.menu_bar_height, 24);
        assert_eq!(chrome.titlebar_height, 32);
        assert_eq!(chrome.tab_bar_height, 28);
        assert_eq!(chrome.status_bar_height, 22);
        assert_eq!(chrome.sidebar_width, 200);
        let content = chrome.content_rect(1000, 800);
        assert_eq!((content.x, content.y), (200, 84));
        assert_eq!((content.width, content.height), (800, 694));
        assert_eq!(chrome.menu_bar_rect(1000, 800).y, 0);
        assert_eq!(chrome.titlebar_rect(1000, 800).y, 24);
        assert_eq!(chrome.tab_bar_rect(1000, 800).y, 56);
        assert_eq!(chrome.status_bar_rect(1000, 800).y, 778);
        let sidebar = chrome.sidebar_rect(1000, 800);
        assert_eq!(
            (sidebar.x, sidebar.y, sidebar.width, sidebar.height),
            (0, 84, 200, 694)
        );
        // Detaching the tab bar hides it even when a height is configured.
        config.set_module(ModuleId::TabBar, false);
        let detached = ChromeGeometry::from_config(&config, TitlebarMode::Custom, 1.0);
        assert_eq!(detached.tab_bar_height, 0);
        assert_eq!(detached.content_rect(1000, 800).y, 56);
    }

    #[test]
    fn skins_have_distinct_titlebar_heights() {
        for (name, expected) in [
            ("macos-terminal", 28),
            ("iterm2", 30),
            ("kitty", 32),
            ("powershell", 32),
        ] {
            let config = UiConfig {
                skin: name.parse().expect("skin"),
                ..UiConfig::default()
            };
            let chrome = ChromeGeometry::from_config(&config, TitlebarMode::Custom, 1.0);
            assert_eq!(chrome.titlebar_height, expected, "{name}");
        }
    }
}
