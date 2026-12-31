// SPDX-License-Identifier: GPL-3.0-or-later

//! Overlay state container and open predicates.

use super::super::palette::PaletteState;
use super::super::paste_confirm::PasteConfirmState;
use super::super::settings::SettingsState;

/// Command palette, settings and paste-confirmation modal state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayState {
    /// Command palette model.
    pub palette: PaletteState,
    /// Settings modal model.
    pub settings: SettingsState,
    /// Unsafe-paste confirmation modal model.
    pub paste: PasteConfirmState,
}

impl OverlayState {
    /// Creates all overlays closed.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether any overlay is open and should receive keyboard input.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.palette.is_open() || self.settings.is_open() || self.paste.is_open()
    }

    /// Whether the command palette is visible.
    #[must_use]
    pub fn palette_open(&self) -> bool {
        self.palette.is_open()
    }

    /// Whether the settings modal is visible.
    #[must_use]
    pub fn settings_open(&self) -> bool {
        self.settings.is_open()
    }

    /// Whether the unsafe-paste confirmation modal is visible.
    #[must_use]
    pub fn paste_open(&self) -> bool {
        self.paste.is_open()
    }
}
