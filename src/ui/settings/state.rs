// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings modal state and lifecycle.

use crate::config::WindowConfig;

use super::skins::builtin_skin_names;

/// Settings modal state. [`SettingsState::open`] copies the applied config into
/// the draft; [`SettingsState::commit`] returns the edited draft and closes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsState {
    pub(super) open: bool,
    pub(super) selected: usize,
    pub(super) draft: WindowConfig,
    pub(super) applied: WindowConfig,
    pub(super) skins: Vec<String>,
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

    pub(super) fn cycle_skin(&mut self, delta: i32) {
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
