// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab title, layout and metadata hashing for the chrome signature.

use std::collections::hash_map::DefaultHasher;
use std::hash::Hash;

use crate::app::state::AppState;

pub(super) fn hash_tabs(state: &AppState, hasher: &mut DefaultHasher) {
    for tab in &state.tabs {
        tab.title.hash(hasher);
        tab.sessions.len().hash(hasher);
        tab.layout.active().hash(hasher);
        tab.events.attention().hash(hasher);
        tab.events.notification().hash(hasher);
        tab.color_override.hash(hasher);
        if let Some(pane) = tab.events.pane(tab.layout.active()) {
            pane.cwd.hash(hasher);
            pane.progress
                .map(|progress| (progress.state, progress.percent))
                .hash(hasher);
        }
    }
}
