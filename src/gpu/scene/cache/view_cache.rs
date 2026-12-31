// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-id cache of uploaded view textures.

use std::collections::HashMap;

use super::super::frame::ViewId;

pub(super) struct CachedView {
    pub(super) texture: wgpu::Texture,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) last_used: u64,
}

/// Reusable cache of uploaded view textures keyed by [`ViewId`].
pub(crate) struct ViewCache {
    pub(super) entries: HashMap<ViewId, CachedView>,
    pub(super) staging: Vec<u8>,
}

impl ViewCache {
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
            staging: Vec::new(),
        }
    }

    pub(crate) fn bind_group(&self, id: ViewId) -> Option<&wgpu::BindGroup> {
        self.entries.get(&id).map(|cached| &cached.bind_group)
    }

    /// Drops cached textures for views that were absent from this frame.
    pub(crate) fn retain(&mut self, frame_index: u64) {
        self.entries
            .retain(|_, cached| cached.last_used == frame_index);
    }
}
