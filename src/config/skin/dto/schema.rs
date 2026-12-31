// SPDX-License-Identifier: GPL-3.0-or-later

//! Raw TOML tables for one custom skin file.

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct SkinFileDto {
    pub(super) name: String,
    pub(super) label: Option<String>,
    pub(super) titlebar: Option<TitlebarDto>,
    pub(super) tabs: Option<TabDto>,
    pub(super) spacing: Option<SpacingDto>,
    pub(super) menu_enabled: Option<bool>,
    pub(super) status_enabled: Option<bool>,
    pub(super) sidebar_enabled: Option<bool>,
    pub(super) menu_labels: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct TitlebarDto {
    pub(super) height: Option<u32>,
    pub(super) controls: Option<ControlsDto>,
    pub(super) background_mix: Option<u8>,
    pub(super) title_scale: Option<u32>,
    pub(super) show_title: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct ControlsDto {
    pub(super) side: Option<String>,
    pub(super) style: Option<String>,
    pub(super) size: Option<u32>,
    pub(super) spacing: Option<u32>,
    pub(super) margin: Option<u32>,
    pub(super) show_title: Option<bool>,
    pub(super) title_centered: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct TabDto {
    pub(super) style: Option<String>,
    pub(super) height: Option<u32>,
    pub(super) max_width: Option<u32>,
    pub(super) min_width: Option<u32>,
    pub(super) show_close: Option<bool>,
    pub(super) accent: Option<String>,
    pub(super) separator: Option<bool>,
    pub(super) active_mix: Option<u8>,
    pub(super) inactive_mix: Option<u8>,
    pub(super) active_accent_mix: Option<u8>,
    pub(super) tab_gap: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct SpacingDto {
    pub(super) padding: Option<u32>,
    pub(super) pane_gap: Option<u32>,
    pub(super) pane_border: Option<u32>,
    pub(super) focus_border: Option<u32>,
    pub(super) corner_radius: Option<u32>,
}
