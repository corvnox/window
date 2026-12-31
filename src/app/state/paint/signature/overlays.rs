// SPDX-License-Identifier: GPL-3.0-or-later

//! Interactive widget and modal state hashing for the chrome signature.

use std::collections::hash_map::DefaultHasher;
use std::hash::Hash;

use crate::app::state::AppState;

pub(super) fn hash_overlays(state: &AppState, hasher: &mut DefaultHasher) {
    state.titlebar_hover.hash(hasher);
    state.context_menu.is_some().hash(hasher);
    if let Some(menu) = state.context_menu {
        menu.anchor.x.to_bits().hash(hasher);
        menu.anchor.y.to_bits().hash(hasher);
        menu.hovered.hash(hasher);
    }
    state.active_scrollbar().hash(hasher);
    state.scrollbar_dragging().hash(hasher);
    state.menu_open.hash(hasher);
    if state.menu_open.is_some() {
        state.cursor.x.to_bits().hash(hasher);
        state.cursor.y.to_bits().hash(hasher);
    }
    state.history_search.is_some().hash(hasher);
    if let Some(search) = &state.history_search {
        search.query().hash(hasher);
        search.status().hash(hasher);
        search.options().hash(hasher);
    }
    let palette = &state.overlays.palette;
    palette.open.hash(hasher);
    palette.query.hash(hasher);
    palette.selected.hash(hasher);
    let settings = &state.overlays.settings;
    settings.is_open().hash(hasher);
    if settings.is_open() {
        settings.selected().hash(hasher);
        format!("{:?}", settings.draft()).hash(hasher);
    }
    let paste = &state.overlays.paste;
    paste.is_open().hash(hasher);
    if paste.is_open() {
        paste.risk().hash(hasher);
        paste.preview().hash(hasher);
    }
}
