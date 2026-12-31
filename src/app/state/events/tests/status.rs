// SPDX-License-Identifier: GPL-3.0-or-later

//! Status and accessibility detail composition tests.

use corvnox_kernel::{CoreEvent, ShellMarkKind};

use super::super::{TabEvents, a11y_details, apply_event, status_details};
use super::support::{denied, pane};

pub(super) fn seeded_meta() -> TabEvents {
    let mut meta = TabEvents::default();
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::CwdChanged("/work".to_owned()),
        denied(),
    );
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 3,
            percent: None,
        },
        denied(),
    );
    apply_event(&mut meta, pane(1), CoreEvent::Bell, denied());
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Notification("done".to_owned()),
        denied(),
    );
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::ShellMark {
            kind: ShellMarkKind::CommandEnd,
            exit_code: Some(0),
        },
        denied(),
    );
    meta
}

#[test]
fn status_and_a11y_details_compose_metadata() {
    let mut meta = TabEvents::default();
    assert!(status_details(&meta, pane(1)).is_empty());
    assert_eq!(a11y_details(&meta, pane(1)), None);

    meta = seeded_meta();
    assert_eq!(
        status_details(&meta, pane(1)),
        vec![
            "cwd /work".to_owned(),
            "busy".to_owned(),
            "bell".to_owned(),
            "note: done".to_owned()
        ]
    );
    assert_eq!(
        a11y_details(&meta, pane(1)).as_deref(),
        Some("cwd /work | busy | bell | note: done | exit 0")
    );
}
