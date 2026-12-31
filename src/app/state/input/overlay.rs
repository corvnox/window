// SPDX-License-Identifier: GPL-3.0-or-later

//! Overlay key routing for palette, settings and paste confirmation modals.

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::input::UiKey;
use crate::ui::OverlayOutcome;

impl AppState {
    /// Whether the palette, settings or paste-confirmation modal is open.
    #[must_use]
    pub fn overlay_open(&self) -> bool {
        self.overlays.is_open() || self.history_search.is_some() || self.workspace.modal_open()
    }

    /// Routes a logical key to the open overlay.
    ///
    /// Returns `false` when no overlay is open so the caller continues with
    /// shortcuts and terminal input.
    pub(crate) fn handle_overlay_key(&mut self, key: UiKey) -> Result<bool, WindowError> {
        match self.overlays.handle_key(key) {
            OverlayOutcome::Ignored => Ok(false),
            OverlayOutcome::Handled => {
                self.dirty = true;
                Ok(true)
            }
            OverlayOutcome::ApplyAction(action) => {
                self.apply_action(action)?;
                self.dirty = true;
                Ok(true)
            }
            OverlayOutcome::ApplyConfig(config) => {
                self.apply_config(config.clone())?;
                self.persist_config(&config);
                self.dirty = true;
                Ok(true)
            }
            OverlayOutcome::ConfirmPaste(text) => {
                self.send_paste_text(&text)?;
                self.dirty = true;
                Ok(true)
            }
        }
    }
}
