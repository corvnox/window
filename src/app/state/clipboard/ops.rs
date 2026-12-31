// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen copy, clipboard paste and paste-confirmation routing.

use crate::app::state::AppState;
use crate::clipboard::PasteRisk;
use crate::error::WindowError;

use super::source::copy_source_text;

impl AppState {
    pub(crate) fn copy_screen(&mut self) -> Result<(), WindowError> {
        let tab = self.active_tab();
        let active = tab.layout.active();
        let screen = tab.active_session()?.pane().screen();
        let selection = tab.selection_for(active);
        let text = copy_source_text(&selection, screen, tab.scroll_offset(active));
        self.clipboard
            .copy_text(&text)
            .map_err(|error| WindowError::Io(error.to_string()))
    }

    pub(crate) fn paste_clipboard(&mut self) -> Result<(), WindowError> {
        let text = self
            .clipboard
            .paste_text()
            .map_err(|error| WindowError::Io(error.to_string()))?;
        let risk = PasteRisk::assess(&text);
        if risk.requires_confirmation() {
            self.overlays.open_paste_confirm(text, risk);
            self.dirty = true;
            return Ok(());
        }
        self.send_paste_text(&text)
    }

    /// Sends clipboard text to the active pane session (after paste checks).
    pub(crate) fn send_paste_text(&mut self, text: &str) -> Result<(), WindowError> {
        self.reset_active_scroll();
        self.active_tab_mut()
            .active_session_mut()?
            .send_paste(text)?;
        self.touch_activity();
        self.dirty = true;
        Ok(())
    }
}
