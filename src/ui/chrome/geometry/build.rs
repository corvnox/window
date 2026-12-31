// SPDX-License-Identifier: GPL-3.0-or-later

//! Config-driven chrome geometry construction.

use corvnox_skins::{
    AccentPosition, SkinRegistry, chrome_layout_with_height, default_modules_from_flags,
};

use super::types::ChromeGeometry;
use crate::config::skin::resolve_skin;
use crate::config::{TitlebarMode, UiConfig};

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
            default_modules_from_flags(skin.menu_enabled, skin.status_enabled, skin.sidebar_enabled)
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
}
