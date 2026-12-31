// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 9;4 progress validation tests.

use corvnox_kernel::CoreEvent;

use super::super::types::ProgressState;
use super::super::{TabEvents, apply_event};
use super::support::{denied, pane};

#[test]
fn progress_validates_bounds_and_state_zero_clears() {
    let mut meta = TabEvents::default();
    let report = apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 1,
            percent: Some(42),
        },
        denied(),
    );
    assert!(report.dirty);
    assert_eq!(
        meta.pane(pane(1)).and_then(|events| events.progress),
        Some(ProgressState {
            state: 1,
            percent: Some(42)
        })
    );
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 4,
            percent: Some(150),
        },
        denied(),
    );
    assert_eq!(
        meta.pane(pane(1)).and_then(|events| events.progress),
        Some(ProgressState {
            state: 4,
            percent: None
        })
    );
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 9,
            percent: Some(10),
        },
        denied(),
    );
    assert_eq!(
        meta.pane(pane(1)).and_then(|events| events.progress),
        Some(ProgressState {
            state: 4,
            percent: None
        })
    );
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 0,
            percent: None,
        },
        denied(),
    );
    assert_eq!(meta.pane(pane(1)).and_then(|events| events.progress), None);
}
