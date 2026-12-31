// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared pump environment references.

use crate::app::state::workspace::WorkspaceState;
use crate::clipboard::Clipboard;
use crate::config::ClipboardConfig;
use winit::window::Window;

pub(super) struct PumpEnv<'a> {
    pub(super) active_index: usize,
    pub(super) clipboard: &'a mut Clipboard,
    pub(super) window: &'a Window,
    pub(super) clipboard_config: ClipboardConfig,
    pub(super) cell_width: u32,
    pub(super) cell_height: u32,
    pub(super) max_blocks: usize,
    pub(super) workspace: &'a mut WorkspaceState,
}
