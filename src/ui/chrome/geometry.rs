// SPDX-License-Identifier: GPL-3.0-or-later

//! Scaled chrome rectangle geometry and pane insets derived from skins.

use corvnox_skins::{AccentPosition, SkinDefinition, SkinRegistry, chrome_layout_with_height};

use crate::config::skin::resolve_skin;
use crate::config::{TitlebarMode, UiConfig};
use crate::panes::Rect;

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

impl ChromeGeometry {
    /// Builds physical geometry for the built-in registry (custom names fall
    /// back to kitty).
    #[must_use]
    pub fn from_config(config: &UiConfig, titlebar: TitlebarMode, scale: f64) -> Self {
        Self::from_config_with_registry(config, titlebar, scale, &SkinRegistry::builtin())
    }

    /// Builds physical geometry resolving the configured skin in `registry`.
    ///
    /// Unknown names fall back to built-in kitty; modules come from the
    /// resolved definition's flags with `[ui.modules]` overrides applied.
    #[must_use]
    pub fn from_config_with_registry(
        config: &UiConfig,
        titlebar: TitlebarMode,
        scale: f64,
        registry: &SkinRegistry,
    ) -> Self {
        let (skin, _warning) = resolve_skin(registry, &config.skin);
        let defaults = registry.default_modules(&skin.name).unwrap_or_else(|| {
            corvnox_skins::default_modules_from_flags(
                skin.menu_enabled,
                skin.status_enabled,
                skin.sidebar_enabled,
            )
        });
        let modules = config.resolved_modules_with_defaults(defaults);
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let px = |value: u32| (f64::from(value) * scale).round().max(0.0) as u32;
        let tab_bar_height = if config.tabs.enabled {
            config.tab_bar_height
        } else {
            0
        };
        let layout = chrome_layout_with_height(
            skin.titlebar.height,
            modules,
            titlebar.is_custom(),
            tab_bar_height,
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
            focus_ring: config.focus_ring,
            tab_width: px(config.tab_width),
            skin,
            tab_indicator: config
                .tab_indicator
                .as_deref()
                .and_then(|value| value.parse::<AccentPosition>().ok()),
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
        let border = if active && self.focus_ring {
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
        if active && self.focus_ring {
            self.focus_border
        } else {
            self.pane_border
        }
    }
}
