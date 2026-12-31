// SPDX-License-Identifier: GPL-3.0-or-later

//! Converts raw skin DTOs into validated definition values.

use corvnox_skins::{ControlsSpec, SkinDefinition, SkinId, SpacingSpec, TabSpec, TitlebarSpec};

use super::schema::SkinFileDto;
use super::style::parse_style;
use crate::config::ConfigError;

impl SkinFileDto {
    pub(super) fn into_definition(self) -> Result<SkinDefinition, ConfigError> {
        let base = SkinDefinition::from(SkinId::Kitty);
        let titlebar_dto = self.titlebar.unwrap_or_default();
        let controls_dto = titlebar_dto.controls.unwrap_or_default();
        let base_controls = base.titlebar.controls;
        let controls = ControlsSpec {
            side: parse_style(
                "titlebar.controls.side",
                controls_dto.side.as_deref(),
                base_controls.side,
            )?,
            style: parse_style(
                "titlebar.controls.style",
                controls_dto.style.as_deref(),
                base_controls.style,
            )?,
            size: controls_dto.size.unwrap_or(base_controls.size),
            spacing: controls_dto.spacing.unwrap_or(base_controls.spacing),
            margin: controls_dto.margin.unwrap_or(base_controls.margin),
            show_title: controls_dto.show_title.unwrap_or(base_controls.show_title),
            title_centered: controls_dto
                .title_centered
                .unwrap_or(base_controls.title_centered),
        };
        let base_titlebar = base.titlebar;
        let titlebar = TitlebarSpec {
            height: titlebar_dto.height.unwrap_or(base_titlebar.height),
            controls,
            background_mix: titlebar_dto
                .background_mix
                .unwrap_or(base_titlebar.background_mix),
            title_scale: titlebar_dto
                .title_scale
                .unwrap_or(base_titlebar.title_scale),
            show_title: titlebar_dto.show_title.unwrap_or(base_titlebar.show_title),
        };
        let tabs_dto = self.tabs.unwrap_or_default();
        let base_tabs = base.tabs;
        let tabs = TabSpec {
            style: parse_style("tabs.style", tabs_dto.style.as_deref(), base_tabs.style)?,
            height: tabs_dto.height.unwrap_or(base_tabs.height),
            max_width: tabs_dto.max_width.unwrap_or(base_tabs.max_width),
            min_width: tabs_dto.min_width.unwrap_or(base_tabs.min_width),
            show_close: tabs_dto.show_close.unwrap_or(base_tabs.show_close),
            accent: parse_style("tabs.accent", tabs_dto.accent.as_deref(), base_tabs.accent)?,
            separator: tabs_dto.separator.unwrap_or(base_tabs.separator),
            active_mix: tabs_dto.active_mix.unwrap_or(base_tabs.active_mix),
            inactive_mix: tabs_dto.inactive_mix.unwrap_or(base_tabs.inactive_mix),
            active_accent_mix: tabs_dto
                .active_accent_mix
                .unwrap_or(base_tabs.active_accent_mix),
            tab_gap: tabs_dto.tab_gap.unwrap_or(base_tabs.tab_gap),
        };
        let spacing_dto = self.spacing.unwrap_or_default();
        let base_spacing = base.spacing;
        let spacing = SpacingSpec {
            padding: spacing_dto.padding.unwrap_or(base_spacing.padding),
            pane_gap: spacing_dto.pane_gap.unwrap_or(base_spacing.pane_gap),
            pane_border: spacing_dto.pane_border.unwrap_or(base_spacing.pane_border),
            focus_border: spacing_dto
                .focus_border
                .unwrap_or(base_spacing.focus_border),
            corner_radius: spacing_dto
                .corner_radius
                .unwrap_or(base_spacing.corner_radius),
        };
        Ok(SkinDefinition {
            name: self.name,
            label: self.label.unwrap_or(base.label),
            titlebar,
            tabs,
            spacing,
            menu_enabled: self.menu_enabled.unwrap_or(base.menu_enabled),
            status_enabled: self.status_enabled.unwrap_or(base.status_enabled),
            sidebar_enabled: self.sidebar_enabled.unwrap_or(base.sidebar_enabled),
            menu_labels: self.menu_labels.unwrap_or(base.menu_labels),
        })
    }
}
