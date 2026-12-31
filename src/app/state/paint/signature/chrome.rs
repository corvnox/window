// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome signature entry point, layout and theme hashing.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::app::state::AppState;

use super::overlays::hash_overlays;
use super::tabs::hash_tabs;

pub(crate) fn chrome_signature(state: &AppState, width: u32, height: u32) -> u64 {
    let mut hasher = DefaultHasher::new();
    width.hash(&mut hasher);
    height.hash(&mut hasher);
    state.scale.to_bits().hash(&mut hasher);
    state.chrome.skin.hash(&mut hasher);
    state.chrome.titlebar_height.hash(&mut hasher);
    state.chrome.tab_bar_height.hash(&mut hasher);
    state.chrome.menu_bar_height.hash(&mut hasher);
    state.chrome.status_bar_height.hash(&mut hasher);
    state.chrome.sidebar_width.hash(&mut hasher);
    state.chrome.pane_gap.hash(&mut hasher);
    state.chrome.pane_border.hash(&mut hasher);
    state.chrome.focus_border.hash(&mut hasher);
    state.chrome.focus_ring.hash(&mut hasher);
    state.chrome.tab_width.hash(&mut hasher);
    state.active.hash(&mut hasher);
    state.config.title.hash(&mut hasher);
    state.config.ui.tab_width.hash(&mut hasher);
    state.config.ui.tabs.hash(&mut hasher);
    state.resolved_modules().hash(&mut hasher);
    hash_tabs(state, &mut hasher);
    hash_theme(state, &mut hasher);
    hash_overlays(state, &mut hasher);
    let (cols, rows) = state.grid_size();
    cols.hash(&mut hasher);
    rows.hash(&mut hasher);
    hasher.finish()
}

fn hash_theme(state: &AppState, hasher: &mut DefaultHasher) {
    let theme = &state.config.theme;
    for value in [
        &theme.background,
        &theme.foreground,
        &theme.cursor,
        &theme.ui_background,
        &theme.ui_foreground,
        &theme.border,
        &theme.focus,
        &theme.selection_bg,
        &theme.selection_fg,
    ] {
        value.hash(hasher);
    }
}
