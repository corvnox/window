// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric and enum adjustments for settings rows.

use super::bounds::{bump, bump_usize, opacity_percent};
use super::field::SettingsField;
use super::state::SettingsState;

impl SettingsState {
    /// Applies numeric/enum adjustments; returns false when `field` is handled
    /// by the boolean/cycling path in [`Self::adjust`].
    pub(super) fn adjust_scalar(&mut self, field: SettingsField, delta: i32) -> bool {
        match field {
            SettingsField::CellWidth => bump(&mut self.draft.cell_width, delta, 1, 256),
            SettingsField::CellHeight => bump(&mut self.draft.cell_height, delta, 1, 256),
            SettingsField::Padding => bump(&mut self.draft.padding, delta, 0, 1024),
            SettingsField::FontSize => bump(&mut self.draft.font.size, delta, 6, 128),
            SettingsField::OpacityPercent => {
                let current = i64::from(opacity_percent(self.draft.opacity));
                let percent = (current + i64::from(delta) * 5).clamp(20, 100);
                self.draft.opacity = percent as f32 / 100.0;
            }
            SettingsField::TitlebarMode => {
                if delta > 0 {
                    self.draft.titlebar_mode = self.draft.titlebar_mode.next();
                } else if delta < 0 {
                    self.draft.titlebar_mode = self.draft.titlebar_mode.previous();
                }
            }
            SettingsField::ThemePreset => {
                if delta > 0 {
                    let next = self.draft.theme.preset.next();
                    self.draft.theme.apply_preset(next);
                } else if delta < 0 {
                    let previous = self.draft.theme.preset.previous();
                    self.draft.theme.apply_preset(previous);
                }
            }
            SettingsField::InterfaceSkin => self.cycle_skin(delta),
            SettingsField::InitialCols => bump(&mut self.draft.initial_cols, delta, 1, 4096),
            SettingsField::InitialRows => bump(&mut self.draft.initial_rows, delta, 1, 2048),
            SettingsField::ScrollbackLines => {
                bump_usize(&mut self.draft.scrollback_lines, delta, 1_000_000);
            }
            SettingsField::TabBarHeight => bump(&mut self.draft.ui.tab_bar_height, delta, 0, 512),
            SettingsField::PaneGap => bump(&mut self.draft.ui.pane_gap, delta, 0, 128),
            SettingsField::PaneBorder => bump(&mut self.draft.ui.pane_border, delta, 0, 64),
            SettingsField::FocusBorder => bump(&mut self.draft.ui.focus_border, delta, 0, 64),
            SettingsField::TabWidth => bump(&mut self.draft.ui.tab_width, delta, 1, 4096),
            SettingsField::ScrollbarMode => {
                if delta > 0 {
                    self.draft.ui.scrollbar.mode = self.draft.ui.scrollbar.mode.next();
                } else if delta < 0 {
                    self.draft.ui.scrollbar.mode = self.draft.ui.scrollbar.mode.previous();
                }
            }
            SettingsField::ScrollbarLineWidth => {
                bump(&mut self.draft.ui.scrollbar.line_width, delta, 1, 16)
            }
            SettingsField::ScrollbarBarWidth => {
                bump(&mut self.draft.ui.scrollbar.bar_width, delta, 3, 64)
            }
            SettingsField::ScrollbarMargin => {
                bump(&mut self.draft.ui.scrollbar.margin, delta, 0, 64)
            }
            SettingsField::ScrollbarMinThumb => {
                bump(&mut self.draft.ui.scrollbar.min_thumb, delta, 4, 256)
            }
            SettingsField::TabFontSize => bump(&mut self.draft.ui.tabs.font_size, delta, 6, 64),
            SettingsField::TabPaddingX => bump(&mut self.draft.ui.tabs.padding_x, delta, 0, 128),
            SettingsField::TabPaddingY => bump(&mut self.draft.ui.tabs.padding_y, delta, 0, 64),
            _ => return false,
        }
        true
    }
}
