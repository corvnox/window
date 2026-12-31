// SPDX-License-Identifier: GPL-3.0-or-later

//! Integration tests for progress, attention, notifications and exit status.

use corvnox_kernel::{CoreEvent, ShellMarkKind};

use super::super::{TabEvents, a11y_details, apply_event, status_details};
use super::support::{denied, pane};

#[test]
fn taskbar_progress_attention_and_notifications_compose_status() {
    let mut meta = TabEvents::default();
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 3,
            percent: Some(60),
        },
        denied(),
    );
    apply_event(&mut meta, pane(1), CoreEvent::Bell, denied());
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Notification("build done".into()),
        denied(),
    );
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::ShellMark {
            kind: ShellMarkKind::CommandEnd,
            exit_code: Some(2),
        },
        denied(),
    );
    let parts = status_details(&meta, pane(1));
    assert!(parts.contains(&"busy 60%".to_owned()));
    assert!(parts.contains(&"bell".to_owned()));
    assert!(parts.contains(&"note: build done".to_owned()));
    let details = a11y_details(&meta, pane(1)).expect("a11y details");
    assert!(details.contains("busy 60%"));
    assert!(details.contains("exit 2"));
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 0,
            percent: None,
        },
        denied(),
    );
    assert!(!status_details(&meta, pane(1)).contains(&"busy 60%".to_owned()));
}
