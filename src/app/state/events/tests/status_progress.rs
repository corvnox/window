// SPDX-License-Identifier: GPL-3.0-or-later

//! Progress labels and ignored event paths in status details.

use corvnox_kernel::{CoreEvent, GraphicsEvent};

use super::super::report::EventReport;
use super::super::{apply_event, status_details};
use super::support::{denied, pane};

#[test]
fn status_details_progress_labels_and_ignored_events() {
    let mut meta = super::status::seeded_meta();
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 1,
            percent: Some(50),
        },
        denied(),
    );
    assert!(status_details(&meta, pane(1)).contains(&"progress 50%".to_owned()));
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 2,
            percent: Some(1),
        },
        denied(),
    );
    assert!(status_details(&meta, pane(1)).contains(&"error 1%".to_owned()));
    apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Progress {
            state: 4,
            percent: None,
        },
        denied(),
    );
    assert!(status_details(&meta, pane(1)).contains(&"warning".to_owned()));
    // Graphics/scroll are no-ops here so the pump keeps its dedicated path.
    let graphics = apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Graphics(GraphicsEvent::Clear),
        denied(),
    );
    assert_eq!(graphics, EventReport::default());
    let scroll = apply_event(
        &mut meta,
        pane(1),
        CoreEvent::Scroll { delta_rows: 3 },
        denied(),
    );
    assert_eq!(scroll, EventReport::default());
}
