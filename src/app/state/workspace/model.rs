// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace feature state owned by the running window.

use std::collections::HashMap;

use crate::config::ExportConfig;
use crate::panes::PaneId;
use crate::workspace::blocks::BlockHistory;
use crate::workspace::broadcast::BroadcastInput;
use crate::workspace::copy_mode::CopyMode;
use crate::workspace::gallery::Gallery;
use crate::workspace::layout::LayoutStore;
use crate::workspace::links::{LinkHover, LinkPolicy};
use crate::workspace::notifications::{ConfirmState, NotificationCenter};
use crate::workspace::panes::DividerDrag;
use crate::workspace::plugins::PluginRegistry;
use crate::workspace::profiles::Profiles;
use crate::workspace::quake::QuakeState;
use crate::workspace::shortcuts::ShortcutMap;
use crate::workspace::ssh_panel::SshPanel;
use crate::workspace::tabs::{QuickSelector, RenameInput};

/// Runtime state for Fase 1 features attached to one AppState.
pub(crate) struct WorkspaceState {
    pub(crate) blocks: HashMap<(u64, PaneId), BlockHistory>,
    pub(crate) rename: RenameInput,
    pub(crate) quick_tabs: QuickSelector,
    pub(crate) saved_layouts: LayoutStore,
    pub(crate) link_policy: LinkPolicy,
    pub(crate) link_hover: LinkHover,
    pub(crate) confirm: ConfirmState,
    pub(crate) notifications: NotificationCenter,
    pub(crate) copy_mode: CopyMode,
    pub(crate) profiles: Profiles,
    pub(crate) profile_index: usize,
    pub(crate) quake: QuakeState,
    pub(crate) broadcast: BroadcastInput,
    pub(crate) gallery: Gallery,
    pub(crate) shortcuts: ShortcutMap,
    pub(crate) ssh: SshPanel,
    pub(crate) plugins: PluginRegistry,
    pub(crate) ime_status: Option<String>,
    pub(crate) dropped_paths: Vec<String>,
    pub(crate) divider_drag: Option<DividerDrag>,
    pub(crate) export_config: ExportConfig,
}

impl WorkspaceState {
    /// Resolves the active profile's shell/cwd/env values.
    pub(crate) fn active_profile(&self) -> Option<&crate::workspace::profiles::Profile> {
        self.profiles.get(self.profile_index)
    }

    /// Reserves a block history for a freshly created pane.
    pub(crate) fn ensure_block_history(&mut self, tab_id: u64, pane: PaneId, max_blocks: usize) {
        self.blocks
            .entry((tab_id, pane))
            .or_insert_with(|| BlockHistory::new(max_blocks));
    }

    /// Drops metadata for closed tabs/panes.
    pub(crate) fn forget_pane(&mut self, tab_id: u64, pane: PaneId) {
        self.blocks.remove(&(tab_id, pane));
    }

    /// Drops metadata for a closed tab.
    pub(crate) fn forget_tab(&mut self, tab_id: u64) {
        self.blocks.retain(|(id, _), _| *id != tab_id);
    }
}
