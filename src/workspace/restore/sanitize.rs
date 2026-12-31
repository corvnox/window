// SPDX-License-Identifier: GPL-3.0-or-later

//! Sanitization and bounds for untrusted restore metadata.

use crate::config::RestoreConfig;
use crate::workspace::layout::PaneShape;

use super::model::{PaneSnapshot, RESTORE_VERSION, RestoreState, TabSnapshot};

/// Sanitizes loaded state against `config`, dropping unsafe/corrupt entries.
#[must_use]
pub fn sanitize_state(mut state: RestoreState, config: &RestoreConfig) -> Option<RestoreState> {
    if state.version != RESTORE_VERSION {
        return None;
    }
    state.tabs.retain_mut(|tab| sanitize_tab(tab, config));
    state.tabs.truncate(config.max_tabs);
    if state.tabs.is_empty() {
        return None;
    }
    state.active_tab = state.active_tab.min(state.tabs.len() - 1);
    Some(state)
}

fn sanitize_tab(tab: &mut TabSnapshot, config: &RestoreConfig) -> bool {
    let title = sanitize_text(&tab.title, 256);
    if title.is_empty() {
        tab.title = "Tab".to_owned();
    } else {
        tab.title = title;
    }
    tab.manual_title = tab
        .manual_title
        .as_deref()
        .map(|raw| sanitize_text(raw, 256))
        .filter(|value| !value.is_empty());
    let max = config.max_panes_per_tab;
    tab.panes.truncate(max);
    if tab.panes.is_empty() {
        tab.panes.push(PaneSnapshot::default());
    }
    for pane in &mut tab.panes {
        pane.cwd = pane
            .cwd
            .as_deref()
            .map(|raw| sanitize_text(raw, 1024))
            .filter(|value| !value.is_empty());
    }
    let shape_ok = tab
        .layout
        .as_mut()
        .is_some_and(|shape| shape.sanitize(max) && shape.pane_count() == tab.panes.len());
    if !shape_ok {
        tab.layout = Some(PaneShape::Leaf(0));
        tab.panes.truncate(1);
    }
    !tab.panes.is_empty()
}

fn sanitize_text(raw: &str, max_chars: usize) -> String {
    raw.chars()
        .filter(|ch| {
            !ch.is_control()
                && !matches!(
                    ch,
                    '\u{200B}'..='\u{200F}'
                        | '\u{2028}'..='\u{202E}'
                        | '\u{2060}'..='\u{206F}'
                        | '\u{FEFF}'
                )
        })
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_owned()
}
