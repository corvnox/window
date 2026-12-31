// SPDX-License-Identifier: GPL-3.0-or-later

use crate::ui::{ContextMenu, ContextMenuAction, UiFont};

fn center(rect: crate::panes::Rect) -> (f64, f64) {
    (
        f64::from(rect.x) + f64::from(rect.width) / 2.0,
        f64::from(rect.y) + f64::from(rect.height) / 2.0,
    )
}

#[test]
fn link_extras_extend_hit_geometry_and_height() {
    let mut font = UiFont::system(13.0, 1.0);
    let extra = [
        (ContextMenuAction::OpenLink, "Open link"),
        (ContextMenuAction::CopyLink, "Copy link"),
    ];
    let menu = ContextMenu::new_with_items(10.0, 10.0, 800, 600, &mut font, false, 1.0, &extra)
        .expect("menu");
    assert_eq!(menu.items.len(), 6);
    let link = menu.items[5].rect;
    assert_eq!(
        menu.action_at(center(link).0, center(link).1),
        Some(ContextMenuAction::CopyLink)
    );
}
