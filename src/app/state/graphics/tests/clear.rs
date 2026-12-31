// SPDX-License-Identifier: GPL-3.0-or-later

//! Clear event graphics store tests.

use corvnox_kernel::GraphicsEvent;

use super::super::{handle_kernel_event, new_store};
use super::support::base64;

#[test]
fn clear_event_drops_all_placements_without_replies() {
    let mut store = new_store();
    let rgb = base64(&[255, 0, 0]);
    let kitty = format!("Ga=T,f=24,s=1,v=1,i=9;{rgb}");
    let outcome = handle_kernel_event(
        &mut store,
        GraphicsEvent::Kitty {
            payload: kitty.as_bytes().to_vec(),
            cursor: corvnox_types::CellPos::new(0, 0),
        },
        10,
        20,
    );
    assert!(outcome.changed);
    assert_eq!(store.placement_count(), 1);
    let cleared = handle_kernel_event(&mut store, GraphicsEvent::Clear, 10, 20);
    assert!(cleared.changed);
    assert!(cleared.replies.is_empty());
    assert_eq!(store.placement_count(), 0);
    assert_eq!(store.image_count(), 0);
}
