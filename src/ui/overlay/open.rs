// SPDX-License-Identifier: GPL-3.0-or-later

//! Overlay open, toggle and close transitions.

use crate::clipboard::PasteRisk;
use crate::config::WindowConfig;

use super::state::OverlayState;

impl OverlayState {
    /// Opens the unsafe-paste confirmation modal, closing other overlays.
    pub fn open_paste_confirm(&mut self, text: String, risk: PasteRisk) {
        self.palette.close();
        self.settings.close();
        self.paste.open(text, risk);
    }

    /// Opens or closes the palette, closing the settings modal first.
    pub fn toggle_palette(&mut self) {
        self.paste.cancel();
        if self.settings.is_open() {
            self.settings.close();
        }
        self.palette.toggle();
    }

    /// Opens or closes the settings modal, closing the palette first.
    ///
    /// Skin cycling uses the built-in list; the app layer uses
    /// [`Self::toggle_settings_with_skins`] to include registered custom skins.
    pub fn toggle_settings(&mut self, config: &WindowConfig) {
        self.toggle_settings_with_skins(config, &[]);
    }

    /// Opens or closes the settings modal with an explicit skin cycling list
    /// (built-ins first, then custom skins); closing ignores the list.
    pub fn toggle_settings_with_skins(&mut self, config: &WindowConfig, skins: &[String]) {
        self.paste.cancel();
        if self.settings.is_open() {
            self.settings.close();
        } else {
            self.palette.close();
            self.settings.open_with_skins(config, skins);
        }
    }

    /// Closes every overlay.
    pub fn close_all(&mut self) {
        self.palette.close();
        self.settings.close();
        self.paste.cancel();
    }
}
