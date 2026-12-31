// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::config::BroadcastConfig;
use crate::panes::PaneId;

#[test]
fn broadcast_is_opt_in_and_bounded() {
    let mut disabled = BroadcastInput::from_config(&BroadcastConfig::default());
    assert!(!disabled.is_enabled());
    assert!(!disabled.toggle());
    assert!(
        disabled
            .targets(PaneId::new(1), &[PaneId::new(1)])
            .is_empty()
    );

    let config = BroadcastConfig {
        enabled: true,
        max_panes: 2,
    };
    let mut broadcast = BroadcastInput::from_config(&config);
    assert!(broadcast.toggle());
    let panes = [
        PaneId::new(1),
        PaneId::new(2),
        PaneId::new(3),
        PaneId::new(3),
    ];
    assert_eq!(
        broadcast.targets(PaneId::new(1), &panes),
        vec![PaneId::new(1), PaneId::new(2)]
    );
    assert_eq!(broadcast.max_panes(), 2);
    assert_eq!(broadcast.targets(PaneId::new(9), &[]), vec![PaneId::new(9)]);
    assert!(!broadcast.toggle());
}
