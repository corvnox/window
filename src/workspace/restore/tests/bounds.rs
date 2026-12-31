// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::RestoreConfig;
use crate::workspace::restore::{PaneSnapshot, sanitize_state};

use super::roundtrip::sample;

#[test]
fn bounds_limit_tabs_and_panes() {
    let mut state = sample();
    for index in 0..10 {
        let mut tab = state.tabs[0].clone();
        tab.title = format!("Tab {index}");
        tab.panes = vec![PaneSnapshot::default(), PaneSnapshot::default()];
        state.tabs.push(tab);
    }
    let config = RestoreConfig {
        max_tabs: 3,
        max_panes_per_tab: 1,
        ..RestoreConfig::default()
    };
    let clean = sanitize_state(state, &config).unwrap();
    assert_eq!(clean.tabs.len(), 3);
    assert!(clean.tabs.iter().all(|tab| tab.panes.len() == 1));
}
