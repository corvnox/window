// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme/skin gallery preview and apply actions.

use crate::app::state::AppState;
use crate::error::WindowError;

impl AppState {
    pub(super) fn ws_gallery_next(&mut self) -> Result<(), WindowError> {
        if !self.workspace.gallery.enabled() {
            return Ok(());
        }
        let Some(entry) = self.workspace.gallery.next_entry().cloned() else {
            return Ok(());
        };
        let index = self.workspace.gallery.index();
        if self.workspace.gallery.live_preview()
            && let Some(config) = self.workspace.gallery.preview_config(&self.config)
        {
            self.apply_config(config)?;
            self.workspace.gallery.set_index(index);
        }
        self.ws_notify(format!("preview {} / {}", entry.skin, entry.preset));
        Ok(())
    }

    pub(super) fn ws_gallery_apply(&mut self) -> Result<(), WindowError> {
        let Some(config) = self.workspace.gallery.preview_config(&self.config) else {
            return Ok(());
        };
        self.apply_config(config.clone())?;
        self.persist_config(&config);
        self.ws_notify("applied gallery theme/skin");
        Ok(())
    }
}
