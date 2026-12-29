// SPDX-License-Identifier: GPL-3.0-or-later

//! Serde TOML DTOs for custom skin files and conversion to [`SkinDefinition`].
//!
//! Every table uses `serde(default, deny_unknown_fields)`; omitted fields
//! inherit the built-in kitty profile. Style enums are parsed from strings via
//! the `corvnox_skins` `FromStr` implementations, then the whole definition is
//! validated with [`SkinDefinition::validate`].

use std::str::FromStr;

use corvnox_skins::{
    ControlsSpec, ParseStyleError, SkinDefinition, SkinId, SpacingSpec, TabSpec, TitlebarSpec,
};
use serde::Deserialize;

use crate::config::ConfigError;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SkinFileDto {
    name: String,
    label: Option<String>,
    titlebar: Option<TitlebarDto>,
    tabs: Option<TabDto>,
    spacing: Option<SpacingDto>,
    menu_enabled: Option<bool>,
    status_enabled: Option<bool>,
    sidebar_enabled: Option<bool>,
    menu_labels: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct TitlebarDto {
    height: Option<u32>,
    controls: Option<ControlsDto>,
    background_mix: Option<u8>,
    title_scale: Option<u32>,
    show_title: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ControlsDto {
    side: Option<String>,
    style: Option<String>,
    size: Option<u32>,
    spacing: Option<u32>,
    margin: Option<u32>,
    show_title: Option<bool>,
    title_centered: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct TabDto {
    style: Option<String>,
    height: Option<u32>,
    max_width: Option<u32>,
    min_width: Option<u32>,
    show_close: Option<bool>,
    accent: Option<String>,
    separator: Option<bool>,
    active_mix: Option<u8>,
    inactive_mix: Option<u8>,
    active_accent_mix: Option<u8>,
    tab_gap: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SpacingDto {
    padding: Option<u32>,
    pane_gap: Option<u32>,
    pane_border: Option<u32>,
    focus_border: Option<u32>,
    corner_radius: Option<u32>,
}

/// Parses and validates one custom skin TOML document.
pub fn parse_skin(text: &str) -> Result<SkinDefinition, ConfigError> {
    let dto: SkinFileDto = toml::from_str(text)
        .map_err(|error| ConfigError::new(format!("invalid skin TOML: {error}")))?;
    let definition = dto.into_definition()?;
    definition
        .validate()
        .map_err(|error| ConfigError::new(format!("invalid skin definition: {error}")))?;
    Ok(definition)
}

impl SkinFileDto {
    fn into_definition(self) -> Result<SkinDefinition, ConfigError> {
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

fn parse_style<T>(field: &str, raw: Option<&str>, default: T) -> Result<T, ConfigError>
where
    T: FromStr<Err = ParseStyleError>,
{
    match raw {
        None => Ok(default),
        Some(value) => value.parse::<T>().map_err(|error| {
            ConfigError::new(format!("{field}: invalid style {value:?}: {error}"))
        }),
    }
}
