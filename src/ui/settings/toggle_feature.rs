// SPDX-License-Identifier: GPL-3.0-or-later

//! Boolean feature toggles for Fase 1 settings rows.

use super::field::SettingsField;
use super::state::SettingsState;

impl SettingsState {
    pub(super) fn toggle_feature(&mut self) -> bool {
        match self.current_field() {
            SettingsField::BlocksEnabled => flip(&mut self.draft.blocks.enabled),
            SettingsField::LinksEnabled => flip(&mut self.draft.links.enabled),
            SettingsField::NotificationsEnabled => flip(&mut self.draft.notifications.enabled),
            SettingsField::RestoreEnabled => flip(&mut self.draft.restore.enabled),
            SettingsField::QuakeEnabled => flip(&mut self.draft.quake.enabled),
            SettingsField::BroadcastEnabled => flip(&mut self.draft.broadcast.enabled),
            SettingsField::CopyModeEnabled => flip(&mut self.draft.copy_mode.enabled),
            SettingsField::ProfilesEnabled => flip(&mut self.draft.profiles.enabled),
            SettingsField::A11yEnabled => flip(&mut self.draft.a11y.enabled),
            SettingsField::GalleryLivePreview => flip(&mut self.draft.gallery.live_preview),
            SettingsField::SshEnabled => flip(&mut self.draft.ssh_panel.enabled),
            SettingsField::PluginsEnabled => flip(&mut self.draft.plugins.enabled),
            SettingsField::ShortcutsEnabled => flip(&mut self.draft.shortcuts.enabled),
            SettingsField::ShellIntegrationEnabled => {
                flip(&mut self.draft.shell_integration.enabled)
            }
            SettingsField::PanesPerPaneZoom => flip(&mut self.draft.panes.per_pane_zoom),
            SettingsField::ExportEnabled => flip(&mut self.draft.export.enabled),
            SettingsField::TabPinBlocksClose => flip(&mut self.draft.tabs.pin_blocks_close),
            SettingsField::CursorBlink => flip(&mut self.draft.cursor.blink),
            SettingsField::MotionReduced => flip(&mut self.draft.motion.reduced),
            _ => false,
        }
    }
}

fn flip(value: &mut bool) -> bool {
    *value = !*value;
    true
}
