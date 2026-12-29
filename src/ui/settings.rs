// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure settings modal model backed by [`WindowConfig`]: edits a draft copy
//! one field at a time; numeric and boolean bounds match config validation.

use crate::config::{ModuleId, SkinId, WindowConfig};

/// Editable settings rows in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsField {
    /// Fallback cell width in logical pixels (`1..=256`).
    CellWidth,
    /// Fallback cell height in logical pixels (`1..=256`).
    CellHeight,
    /// Terminal padding in logical pixels (`0..=1024`).
    Padding,
    /// System font size in logical pixels (`6..=128`).
    FontSize,
    /// Prefer the system monospace font (`false` keeps the bitmap font).
    UseSystemFont,
    /// Window opacity percentage (`20..=100`, 5-point steps).
    OpacityPercent,
    /// Window decoration strategy (`native`, `custom`, `hidden`).
    TitlebarMode,
    /// Theme preset (`berlin`, `london`, `dracula`, `solarized-dark`).
    ThemePreset,
    /// Interchangeable interface skin id (built-in or custom registered skin).
    InterfaceSkin,
    /// Attach/detach the client-side titlebar module.
    TitlebarModule,
    /// Attach/detach the tab bar module.
    TabBarModule,
    /// Attach/detach the menu bar module.
    MenuBarModule,
    /// Attach/detach the status bar module.
    StatusBarModule,
    /// Attach/detach the sidebar module.
    SidebarModule,
    /// Initial terminal columns (`1..=4096`).
    InitialCols,
    /// Initial terminal rows (`1..=2048`).
    InitialRows,
    /// Requested scrollback lines (`0..=1_000_000`).
    ScrollbackLines,
    /// Tab strip height in logical pixels (`0..=512`).
    TabBarHeight,
    /// Gap around and between panes in logical pixels (`0..=128`).
    PaneGap,
    /// Inactive pane border thickness (`0..=64`).
    PaneBorder,
    /// Active pane focus border thickness (`0..=64`).
    FocusBorder,
    /// Maximum tab slot width in logical pixels (`1..=4096`).
    TabWidth,
    /// Scrollbar mode (`hidden`, `line`, `bar`).
    ScrollbarMode,
    /// Minimal line thickness in logical pixels (`1..=16`).
    ScrollbarLineWidth,
    /// Bar track/thumb thickness in logical pixels (`3..=64`).
    ScrollbarBarWidth,
    /// Gap from the pane edge in logical pixels (`0..=64`).
    ScrollbarMargin,
    /// Minimum thumb length in logical pixels (`4..=256`).
    ScrollbarMinThumb,
    /// Tab label font size in logical pixels (`6..=64`).
    TabFontSize,
    /// Tab strip horizontal padding in logical pixels (`0..=128`).
    TabPaddingX,
    /// Tab strip vertical padding in logical pixels (`0..=64`).
    TabPaddingY,
}

impl SettingsField {
    /// Every editable field in display order.
    pub const ALL: [Self; 30] = [
        Self::CellWidth,
        Self::CellHeight,
        Self::Padding,
        Self::FontSize,
        Self::UseSystemFont,
        Self::OpacityPercent,
        Self::TitlebarMode,
        Self::ThemePreset,
        Self::InterfaceSkin,
        Self::TitlebarModule,
        Self::TabBarModule,
        Self::MenuBarModule,
        Self::StatusBarModule,
        Self::SidebarModule,
        Self::InitialCols,
        Self::InitialRows,
        Self::ScrollbackLines,
        Self::TabBarHeight,
        Self::PaneGap,
        Self::PaneBorder,
        Self::FocusBorder,
        Self::TabWidth,
        Self::ScrollbarMode,
        Self::ScrollbarLineWidth,
        Self::ScrollbarBarWidth,
        Self::ScrollbarMargin,
        Self::ScrollbarMinThumb,
        Self::TabFontSize,
        Self::TabPaddingX,
        Self::TabPaddingY,
    ];

    /// Short English row label shown in the settings modal.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CellWidth => "Cell width (fallback)",
            Self::CellHeight => "Cell height (fallback)",
            Self::Padding => "Padding",
            Self::FontSize => "Font size",
            Self::UseSystemFont => "Use system font",
            Self::OpacityPercent => "Opacity",
            Self::TitlebarMode => "Titlebar mode",
            Self::ThemePreset => "Theme preset",
            Self::InterfaceSkin => "Interface skin",
            Self::TitlebarModule => "Titlebar module",
            Self::TabBarModule => "Tab bar module",
            Self::MenuBarModule => "Menu bar module",
            Self::StatusBarModule => "Status bar module",
            Self::SidebarModule => "Sidebar module",
            Self::InitialCols => "Initial columns",
            Self::InitialRows => "Initial rows",
            Self::ScrollbackLines => "Scrollback lines",
            Self::TabBarHeight => "Tab bar height",
            Self::PaneGap => "Pane gap",
            Self::PaneBorder => "Pane border",
            Self::FocusBorder => "Focus border",
            Self::TabWidth => "Tab width",
            Self::ScrollbarMode => "Scrollbar mode",
            Self::ScrollbarLineWidth => "Scrollbar line width",
            Self::ScrollbarBarWidth => "Scrollbar bar width",
            Self::ScrollbarMargin => "Scrollbar margin",
            Self::ScrollbarMinThumb => "Scrollbar min thumb",
            Self::TabFontSize => "Tab font size",
            Self::TabPaddingX => "Tab padding X",
            Self::TabPaddingY => "Tab padding Y",
        }
    }
}

/// Settings modal state. [`SettingsState::open`] copies the applied config into
/// the draft; [`SettingsState::commit`] returns the edited draft and closes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsState {
    open: bool,
    selected: usize,
    draft: WindowConfig,
    applied: WindowConfig,
    skins: Vec<String>,
}

impl SettingsState {
    /// Opens the modal with a copy of `config` and the first field selected.
    ///
    /// Skin cycling uses the four built-in skins; the app layer uses
    /// [`Self::open_with_skins`] to include registered custom skins.
    pub fn open(&mut self, config: &WindowConfig) {
        self.open_with_skins(config, &[]);
    }

    /// Opens the modal with an explicit skin cycling list (built-ins first,
    /// then custom skins). An empty list falls back to the built-ins.
    pub fn open_with_skins(&mut self, config: &WindowConfig, skins: &[String]) {
        self.applied = config.clone();
        self.draft = config.clone();
        self.selected = 0;
        self.open = true;
        self.skins = if skins.is_empty() {
            builtin_skin_names()
        } else {
            skins.to_vec()
        };
    }

    /// Closes the modal, discarding draft edits and restoring the applied config.
    pub fn close(&mut self) {
        self.draft = self.applied.clone();
        self.open = false;
    }

    /// Whether the modal is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Number of editable fields.
    #[must_use]
    pub const fn field_count(&self) -> usize {
        SettingsField::ALL.len()
    }

    /// Selected row index clamped to the field list.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected.min(self.field_count() - 1)
    }

    /// Currently selected field; out-of-range selections clamp to the last row.
    #[must_use]
    pub fn current_field(&self) -> SettingsField {
        SettingsField::ALL[self.selected()]
    }

    /// Field at row `index`, clamped to the last row.
    #[must_use]
    pub fn field_at(&self, index: usize) -> SettingsField {
        SettingsField::ALL[index.min(self.field_count() - 1)]
    }

    /// Selects the next field, wrapping past the last row.
    pub fn next_field(&mut self) {
        self.selected = (self.selected() + 1) % self.field_count();
    }

    /// Selects the previous field, wrapping before the first row.
    pub fn previous_field(&mut self) {
        let last = self.field_count() - 1;
        self.selected = (self.selected() + last) % self.field_count();
    }

    /// Display value of `field` from the current draft.
    #[must_use]
    pub fn value_of(&self, field: SettingsField) -> String {
        match field {
            SettingsField::CellWidth => self.draft.cell_width.to_string(),
            SettingsField::CellHeight => self.draft.cell_height.to_string(),
            SettingsField::Padding => self.draft.padding.to_string(),
            SettingsField::FontSize => self.draft.font.size.to_string(),
            SettingsField::UseSystemFont => self.draft.system_font_enabled().to_string(),
            SettingsField::OpacityPercent => {
                format!("{}%", opacity_percent(self.draft.opacity))
            }
            SettingsField::TitlebarMode => self.draft.titlebar_mode.as_str().to_owned(),
            SettingsField::ThemePreset => self.draft.theme.preset.as_str().to_owned(),
            SettingsField::InterfaceSkin => self.draft.ui.skin.clone(),
            SettingsField::TitlebarModule => {
                self.draft.ui.module_enabled(ModuleId::Titlebar).to_string()
            }
            SettingsField::TabBarModule => {
                self.draft.ui.module_enabled(ModuleId::TabBar).to_string()
            }
            SettingsField::MenuBarModule => {
                self.draft.ui.module_enabled(ModuleId::MenuBar).to_string()
            }
            SettingsField::StatusBarModule => self
                .draft
                .ui
                .module_enabled(ModuleId::StatusBar)
                .to_string(),
            SettingsField::SidebarModule => {
                self.draft.ui.module_enabled(ModuleId::Sidebar).to_string()
            }
            SettingsField::InitialCols => self.draft.initial_cols.to_string(),
            SettingsField::InitialRows => self.draft.initial_rows.to_string(),
            SettingsField::ScrollbackLines => self.draft.scrollback_lines.to_string(),
            SettingsField::TabBarHeight => self.draft.ui.tab_bar_height.to_string(),
            SettingsField::PaneGap => self.draft.ui.pane_gap.to_string(),
            SettingsField::PaneBorder => self.draft.ui.pane_border.to_string(),
            SettingsField::FocusBorder => self.draft.ui.focus_border.to_string(),
            SettingsField::TabWidth => self.draft.ui.tab_width.to_string(),
            SettingsField::ScrollbarMode => self.draft.ui.scrollbar.mode.as_str().to_owned(),
            SettingsField::ScrollbarLineWidth => self.draft.ui.scrollbar.line_width.to_string(),
            SettingsField::ScrollbarBarWidth => self.draft.ui.scrollbar.bar_width.to_string(),
            SettingsField::ScrollbarMargin => self.draft.ui.scrollbar.margin.to_string(),
            SettingsField::ScrollbarMinThumb => self.draft.ui.scrollbar.min_thumb.to_string(),
            SettingsField::TabFontSize => self.draft.ui.tabs.font_size.to_string(),
            SettingsField::TabPaddingX => self.draft.ui.tabs.padding_x.to_string(),
            SettingsField::TabPaddingY => self.draft.ui.tabs.padding_y.to_string(),
        }
    }

    /// Display value of the selected field.
    #[must_use]
    pub fn value_label(&self) -> String {
        self.value_of(self.current_field())
    }

    /// Adjusts the selected field by `delta`, clamping numeric fields to their
    /// valid ranges and cycling enum fields. Boolean `UseSystemFont` is left
    /// unchanged by `adjust`; use [`Self::toggle`].
    pub fn adjust(&mut self, delta: i32) {
        match self.current_field() {
            SettingsField::CellWidth => bump(&mut self.draft.cell_width, delta, 1, 256),
            SettingsField::CellHeight => bump(&mut self.draft.cell_height, delta, 1, 256),
            SettingsField::Padding => bump(&mut self.draft.padding, delta, 0, 1024),
            SettingsField::FontSize => bump(&mut self.draft.font.size, delta, 6, 128),
            SettingsField::UseSystemFont => {}
            SettingsField::OpacityPercent => {
                let current = i64::from(opacity_percent(self.draft.opacity));
                let step = i64::from(delta) * 5;
                let percent = (current + step).clamp(20, 100);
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
            SettingsField::TitlebarModule
            | SettingsField::TabBarModule
            | SettingsField::MenuBarModule
            | SettingsField::StatusBarModule
            | SettingsField::SidebarModule => {}
            SettingsField::InitialCols => bump(&mut self.draft.initial_cols, delta, 1, 4096),
            SettingsField::InitialRows => bump(&mut self.draft.initial_rows, delta, 1, 2048),
            SettingsField::ScrollbackLines => {
                bump_usize(&mut self.draft.scrollback_lines, delta, 1_000_000);
            }
            SettingsField::TabBarHeight => {
                bump(&mut self.draft.ui.tab_bar_height, delta, 0, 512);
            }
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
                bump(&mut self.draft.ui.scrollbar.line_width, delta, 1, 16);
            }
            SettingsField::ScrollbarBarWidth => {
                bump(&mut self.draft.ui.scrollbar.bar_width, delta, 3, 64);
            }
            SettingsField::ScrollbarMargin => {
                bump(&mut self.draft.ui.scrollbar.margin, delta, 0, 64);
            }
            SettingsField::ScrollbarMinThumb => {
                bump(&mut self.draft.ui.scrollbar.min_thumb, delta, 4, 256);
            }
            SettingsField::TabFontSize => bump(&mut self.draft.ui.tabs.font_size, delta, 6, 64),
            SettingsField::TabPaddingX => bump(&mut self.draft.ui.tabs.padding_x, delta, 0, 128),
            SettingsField::TabPaddingY => bump(&mut self.draft.ui.tabs.padding_y, delta, 0, 64),
        }
    }

    /// Increments (or cycles forward) the selected field by one step.
    pub fn increment(&mut self) {
        self.adjust(1);
    }

    /// Decrements (or cycles backward) the selected field by one step.
    pub fn decrement(&mut self) {
        self.adjust(-1);
    }

    /// Toggles a boolean enum row; returns whether it changed.
    pub fn toggle(&mut self) -> bool {
        match self.current_field() {
            SettingsField::UseSystemFont => {
                let next = !self.draft.system_font_enabled();
                self.draft.set_system_font(next);
                true
            }
            SettingsField::TitlebarMode => {
                self.draft.titlebar_mode = self.draft.titlebar_mode.next();
                true
            }
            SettingsField::ThemePreset => {
                let next = self.draft.theme.preset.next();
                self.draft.theme.apply_preset(next);
                true
            }
            SettingsField::InterfaceSkin => {
                self.cycle_skin(1);
                true
            }
            SettingsField::TitlebarModule => {
                self.draft.ui.toggle_module(ModuleId::Titlebar);
                true
            }
            SettingsField::TabBarModule => {
                self.draft.ui.toggle_module(ModuleId::TabBar);
                true
            }
            SettingsField::MenuBarModule => {
                self.draft.ui.toggle_module(ModuleId::MenuBar);
                true
            }
            SettingsField::StatusBarModule => {
                self.draft.ui.toggle_module(ModuleId::StatusBar);
                true
            }
            SettingsField::SidebarModule => {
                self.draft.ui.toggle_module(ModuleId::Sidebar);
                true
            }
            SettingsField::ScrollbarMode => {
                self.draft.ui.scrollbar.mode = self.draft.ui.scrollbar.mode.next();
                true
            }
            _ => false,
        }
    }

    /// Closes the modal, remembers the edited draft as applied and returns it.
    pub fn commit(&mut self) -> WindowConfig {
        self.applied = self.draft.clone();
        self.open = false;
        self.draft.clone()
    }

    /// Current config draft, including uncommitted edits.
    #[must_use]
    pub const fn draft(&self) -> &WindowConfig {
        &self.draft
    }

    fn cycle_skin(&mut self, delta: i32) {
        if delta == 0 {
            return;
        }
        let names = if self.skins.is_empty() {
            builtin_skin_names()
        } else {
            self.skins.clone()
        };
        if let Some(next) =
            crate::config::skin::cycle_skin_name(&self.draft.ui.skin, &names, delta > 0)
        {
            self.draft.ui.skin = next;
        }
    }
}

fn builtin_skin_names() -> Vec<String> {
    SkinId::ALL
        .iter()
        .map(|skin| skin.as_str().to_owned())
        .collect()
}

fn opacity_percent(opacity: f32) -> u32 {
    (opacity * 100.0).round().clamp(20.0, 100.0) as u32
}

fn bump(value: &mut u32, delta: i32, min: u32, max: u32) {
    let next = (i64::from(*value) + i64::from(delta)).clamp(i64::from(min), i64::from(max));
    *value = next as u32;
}

fn bump_usize(value: &mut usize, delta: i32, max: usize) {
    let current = (*value).min(max) as i64;
    *value = (current + i64::from(delta)).clamp(0, max as i64) as usize;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        FontConfig, ScrollbarMode, ThemeConfig, ThemePreset, TitlebarMode, UiConfig,
    };

    const DEFAULT_VALUES: [&str; 30] = [
        "8", "16", "10", "12", "true", "100%", "native", "berlin", "kitty", "true", "true",
        "false", "false", "false", "120", "36", "10000", "36", "2", "0", "2", "180", "line", "2",
        "12", "2", "24", "13", "14", "5",
    ];

    const BOUNDS: [(SettingsField, &str, &str); 20] = [
        (SettingsField::CellWidth, "1", "256"),
        (SettingsField::CellHeight, "1", "256"),
        (SettingsField::Padding, "0", "1024"),
        (SettingsField::FontSize, "6", "128"),
        (SettingsField::OpacityPercent, "20%", "100%"),
        (SettingsField::InitialCols, "1", "4096"),
        (SettingsField::InitialRows, "1", "2048"),
        (SettingsField::ScrollbackLines, "0", "1000000"),
        (SettingsField::TabBarHeight, "0", "512"),
        (SettingsField::PaneGap, "0", "128"),
        (SettingsField::PaneBorder, "0", "64"),
        (SettingsField::FocusBorder, "0", "64"),
        (SettingsField::TabWidth, "1", "4096"),
        (SettingsField::ScrollbarLineWidth, "1", "16"),
        (SettingsField::ScrollbarBarWidth, "3", "64"),
        (SettingsField::ScrollbarMargin, "0", "64"),
        (SettingsField::ScrollbarMinThumb, "4", "256"),
        (SettingsField::TabFontSize, "6", "64"),
        (SettingsField::TabPaddingX, "0", "128"),
        (SettingsField::TabPaddingY, "0", "64"),
    ];

    fn opened(config: &WindowConfig) -> SettingsState {
        let mut state = SettingsState::default();
        state.open(config);
        state
    }

    fn select(state: &mut SettingsState, field: SettingsField) {
        for _ in 0..state.field_count() {
            if state.current_field() == field {
                return;
            }
            state.next_field();
        }
        panic!("field {field:?} not reachable");
    }

    #[test]
    fn defaults_and_field_catalog() {
        let mut state = SettingsState::default();
        assert!(!state.is_open());
        assert_eq!(state.current_field(), SettingsField::CellWidth);
        assert_eq!(state.value_label(), "8");
        assert_eq!(state.draft(), &WindowConfig::default());
        assert_eq!(state.field_count(), 30);
        assert_eq!(SettingsField::ALL.len(), 30);
        state.open(&WindowConfig::default());
        for (index, field) in SettingsField::ALL.into_iter().enumerate() {
            assert_eq!(state.field_at(index), field);
            assert_eq!(state.current_field(), field);
            assert_eq!(state.value_label(), DEFAULT_VALUES[index], "{field:?}");
            assert_eq!(state.value_of(field), DEFAULT_VALUES[index], "{field:?}");
            assert!(!field.label().is_empty());
            assert!(!SettingsField::ALL[..index].contains(&field));
            if index + 1 < state.field_count() {
                state.next_field();
            }
        }
        assert_eq!(state.selected(), 29);
        assert_eq!(state.field_at(999), SettingsField::TabPaddingY);
    }

    #[test]
    fn navigation_wraps_and_open_resets_draft() {
        let config = WindowConfig::default();
        let mut state = opened(&config);
        assert!(state.is_open());
        state.next_field();
        assert_eq!(state.current_field(), SettingsField::CellHeight);
        state.previous_field();
        state.previous_field();
        assert_eq!(state.current_field(), SettingsField::TabPaddingY);
        state.next_field();
        assert_eq!(state.current_field(), SettingsField::CellWidth);
        state.adjust(5);
        assert_eq!(state.draft().cell_width, 13);
        state.selected = usize::MAX;
        assert_eq!(state.current_field(), SettingsField::TabPaddingY);
        state.next_field();
        assert_eq!(state.current_field(), SettingsField::CellWidth);
        state.close();
        assert!(!state.is_open());
        assert_eq!(state.draft(), &config);
        state.adjust(1);
        state.open(&config);
        assert_eq!(state.current_field(), SettingsField::CellWidth);
        assert_eq!(state.draft(), &config);
    }

    #[test]
    fn adjust_clamps_every_numeric_field_to_config_bounds() {
        for (field, min, max) in BOUNDS {
            let mut state = opened(&WindowConfig::default());
            select(&mut state, field);
            state.adjust(i32::MAX);
            assert_eq!(state.value_label(), max, "{field:?} max");
            state.increment();
            assert_eq!(state.value_label(), max, "{field:?} increment at max");
            state.adjust(i32::MIN);
            assert_eq!(state.value_label(), min, "{field:?} min");
            state.decrement();
            assert_eq!(state.value_label(), min, "{field:?} decrement at min");
            state.adjust(1);
            assert_ne!(state.value_label(), min, "{field:?} leaves min");
            state.adjust(-1);
            assert_eq!(state.value_label(), min, "{field:?} returns to min");
            state.next_field();
            assert_eq!(
                state.current_field(),
                SettingsField::ALL[(field as usize + 1) % state.field_count()]
            );
        }
    }

    #[test]
    fn toggle_edits_boolean_and_enum_fields() {
        let mut state = opened(&WindowConfig::default());
        assert!(!state.toggle());
        assert_eq!(state.value_label(), "8");
        select(&mut state, SettingsField::UseSystemFont);
        assert_eq!(state.value_label(), "true");
        assert!(state.toggle());
        assert!(!state.draft().system_font_enabled());
        assert_eq!(state.value_label(), "false");
        assert!(state.toggle());
        assert!(state.draft().system_font_enabled());
        assert!(state.toggle());
        assert!(!state.draft().system_font_enabled());
        state.adjust(1);
        state.increment();
        state.adjust(-1);
        state.decrement();
        assert!(!state.draft().system_font_enabled());
        assert_eq!(state.value_label(), "false");

        select(&mut state, SettingsField::TitlebarMode);
        assert_eq!(state.value_label(), "native");
        assert!(state.toggle());
        assert_eq!(state.draft().titlebar_mode, TitlebarMode::Custom);
        assert_eq!(state.value_label(), "custom");
        state.increment();
        assert_eq!(state.draft().titlebar_mode, TitlebarMode::Hidden);
        state.decrement();
        state.decrement();
        assert_eq!(state.draft().titlebar_mode, TitlebarMode::Native);

        select(&mut state, SettingsField::ThemePreset);
        assert_eq!(state.value_label(), "berlin");
        assert!(state.toggle());
        assert_eq!(state.draft().theme.preset, ThemePreset::London);
        assert_eq!(state.draft().theme.background, "#ffffff");
        state.increment();
        assert_eq!(state.draft().theme.preset, ThemePreset::Dracula);
        state.decrement();
        state.decrement();
        assert_eq!(state.draft().theme.preset, ThemePreset::Berlin);
        assert_eq!(state.value_label(), "berlin");

        select(&mut state, SettingsField::ScrollbarMode);
        assert_eq!(state.value_label(), "line");
        assert!(state.toggle());
        assert_eq!(state.draft().ui.scrollbar.mode, ScrollbarMode::Bar);
        assert_eq!(state.value_label(), "bar");
        state.increment();
        assert_eq!(state.draft().ui.scrollbar.mode, ScrollbarMode::Hidden);
        state.decrement();
        state.decrement();
        assert_eq!(state.draft().ui.scrollbar.mode, ScrollbarMode::Line);
        assert_eq!(state.value_label(), "line");
        select(&mut state, SettingsField::ScrollbarLineWidth);
        state.adjust(2);
        assert_eq!(state.draft().ui.scrollbar.line_width, 4);
        select(&mut state, SettingsField::ScrollbarMinThumb);
        state.adjust(8);
        assert_eq!(state.draft().ui.scrollbar.min_thumb, 32);
        select(&mut state, SettingsField::TabFontSize);
        state.adjust(2);
        assert_eq!(state.draft().ui.tabs.font_size, 15);
        select(&mut state, SettingsField::TabPaddingX);
        state.adjust(4);
        assert_eq!(state.draft().ui.tabs.padding_x, 18);
        select(&mut state, SettingsField::TabPaddingY);
        state.adjust(-2);
        assert_eq!(state.draft().ui.tabs.padding_y, 3);

        let disabled = WindowConfig {
            font: FontConfig {
                use_system: false,
                ..FontConfig::default()
            },
            ..WindowConfig::default()
        };
        let mut state = opened(&disabled);
        select(&mut state, SettingsField::UseSystemFont);
        assert_eq!(state.value_label(), "false");
        state.toggle();
        assert_eq!(state.value_label(), "true");
    }

    #[test]
    fn skin_and_module_fields_cycle_toggle_and_commit() {
        use crate::config::ModuleId;
        let config = WindowConfig::default();
        let mut state = opened(&config);
        select(&mut state, SettingsField::InterfaceSkin);
        assert_eq!(state.value_label(), "kitty");
        state.increment();
        assert_eq!(state.value_label(), "powershell");
        state.decrement();
        state.decrement();
        assert_eq!(state.value_label(), "iterm2");
        select(&mut state, SettingsField::MenuBarModule);
        assert_eq!(state.value_label(), "true");
        assert!(state.toggle());
        assert_eq!(state.value_label(), "false");
        select(&mut state, SettingsField::SidebarModule);
        assert_eq!(state.value_label(), "false");
        assert!(state.toggle());
        assert_eq!(state.value_label(), "true");
        let committed = state.commit();
        assert_eq!(committed.ui.skin, "iterm2");
        assert!(!committed.ui.module_enabled(ModuleId::MenuBar));
        assert!(committed.ui.module_enabled(ModuleId::Sidebar));
    }

    #[test]
    fn interface_skin_cycles_through_custom_registry_order() {
        let config = WindowConfig::default();
        let mut skins: Vec<String> = SkinId::ALL
            .iter()
            .map(|skin| skin.as_str().to_owned())
            .collect();
        skins.push(String::from("aurora"));
        let mut state = SettingsState::default();
        state.open_with_skins(&config, &skins);
        select(&mut state, SettingsField::InterfaceSkin);
        assert_eq!(state.value_label(), "kitty");
        state.increment();
        assert_eq!(state.value_label(), "powershell");
        state.increment();
        assert_eq!(state.value_label(), "aurora");
        state.increment();
        assert_eq!(state.value_label(), "macos-terminal");
        state.decrement();
        assert_eq!(state.value_label(), "aurora");
        assert!(state.toggle());
        assert_eq!(state.value_label(), "macos-terminal");
        // An unknown configured name resolves through kitty before cycling.
        let unknown = WindowConfig {
            ui: UiConfig {
                skin: String::from("ghost"),
                ..UiConfig::default()
            },
            ..WindowConfig::default()
        };
        let mut state = SettingsState::default();
        state.open_with_skins(&unknown, &skins);
        select(&mut state, SettingsField::InterfaceSkin);
        state.increment();
        assert_eq!(state.value_label(), "powershell");
    }

    #[test]
    fn commit_returns_edited_draft_and_keeps_non_editable_fields() {
        let config = WindowConfig {
            title: "Custom Title".to_owned(),
            ui: UiConfig {
                tab_width: 240,
                ..UiConfig::default()
            },
            theme: ThemeConfig {
                background: "#010203".to_owned(),
                ..ThemeConfig::default()
            },
            font: FontConfig {
                use_system: false,
                ..FontConfig::default()
            },
            use_system_font: None,
            ..WindowConfig::default()
        };
        let mut state = opened(&config);
        state.adjust(4);
        assert_eq!(state.draft().cell_width, 12);
        state.next_field();
        state.adjust(-4);
        assert_eq!(state.draft().cell_height, 12);
        select(&mut state, SettingsField::UseSystemFont);
        assert!(state.toggle());
        select(&mut state, SettingsField::FontSize);
        state.adjust(2);
        assert_eq!(state.draft().font.size, 14);
        select(&mut state, SettingsField::OpacityPercent);
        state.adjust(-4);
        assert_eq!(state.value_label(), "80%");
        select(&mut state, SettingsField::TitlebarMode);
        state.toggle();
        select(&mut state, SettingsField::ThemePreset);
        state.toggle();
        let committed = state.commit();
        assert!(!state.is_open());
        assert_eq!(state.draft(), &committed);
        assert_eq!(committed.cell_width, 12);
        assert_eq!(committed.cell_height, 12);
        assert!(committed.system_font_enabled());
        assert_eq!(committed.font.size, 14);
        assert!((committed.opacity - 0.8).abs() < 1.0e-6);
        assert_eq!(committed.titlebar_mode, TitlebarMode::Custom);
        assert_eq!(committed.theme.preset, ThemePreset::London);
        assert_eq!(committed.theme.background, "#ffffff");
        assert_eq!(committed.ui.tab_width, 240);
        assert_eq!(committed.title, "Custom Title");

        let mut reopened = opened(&committed);
        assert_eq!(reopened.value_label(), "12");
        reopened.adjust(1);
        reopened.close();
        assert!(!reopened.is_open());
        assert_eq!(reopened.draft(), &committed);
        reopened.open(&committed);
        assert_eq!(reopened.value_label(), "12");
    }
}
