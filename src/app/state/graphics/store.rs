// SPDX-License-Identifier: GPL-3.0-or-later

//! Graphics store creation and kernel graphics event routing.

use corvnox_graphics::{GraphicsOutcome, GraphicsPayload, GraphicsStore, Limits};
use corvnox_kernel::GraphicsEvent;

/// Creates a bounded graphics store with default quotas.
pub(crate) fn new_store() -> GraphicsStore {
    let mut store = GraphicsStore::new(Limits::default());
    store.set_cell_size(8, 16);
    store
}

/// Routes a kernel graphics event into the pane's bounded store.
pub(crate) fn handle_kernel_event(
    store: &mut GraphicsStore,
    event: GraphicsEvent,
    cell_width: u32,
    cell_height: u32,
) -> GraphicsOutcome {
    store.set_cell_size(cell_width.max(1), cell_height.max(1));
    let row =
        |cursor: corvnox_types::CellPos| -> u32 { u32::try_from(cursor.row).unwrap_or(u32::MAX) };
    let col =
        |cursor: corvnox_types::CellPos| -> u32 { u32::try_from(cursor.col).unwrap_or(u32::MAX) };
    match event {
        GraphicsEvent::Iterm2 { payload, cursor } => store.handle(GraphicsPayload::Iterm2 {
            payload: &payload,
            row: row(cursor),
            col: col(cursor),
        }),
        GraphicsEvent::Sixel {
            params,
            payload,
            cursor,
        } => store.handle(GraphicsPayload::Sixel {
            params,
            payload: &payload,
            row: row(cursor),
            col: col(cursor),
        }),
        GraphicsEvent::Kitty { payload, cursor } => store.handle(GraphicsPayload::Kitty {
            payload: &payload,
            row: row(cursor),
            col: col(cursor),
        }),
        GraphicsEvent::Clear => {
            store.clear();
            GraphicsOutcome {
                changed: true,
                replies: Vec::new(),
            }
        }
    }
}
