// SPDX-License-Identifier: GPL-3.0-or-later

use crate::panes::Rect;
use crate::ui::{Canvas, Color, UiFont};

use crate::ui::{ContextMenu, ContextMenuAction, ContextMenuColors};

fn menu(copy_enabled: bool) -> ContextMenu {
    let mut font = UiFont::system(13.0, 1.0);
    ContextMenu::new(200.0, 100.0, 800, 600, &mut font, copy_enabled, 1.0).expect("menu")
}

fn center(rect: Rect) -> (f64, f64) {
    (
        f64::from(rect.x) + f64::from(rect.width) / 2.0,
        f64::from(rect.y) + f64::from(rect.height) / 2.0,
    )
}

#[test]
fn clamps_to_window_edges() {
    let mut font = UiFont::system(13.0, 1.0);
    let edge = ContextMenu::new(900.0, 700.0, 800, 600, &mut font, true, 1.0).expect("menu");
    let panel = edge.panel();
    assert!(panel.x + panel.width <= 800);
    assert!(panel.y + panel.height <= 600);
    assert!(ContextMenu::new(f64::NAN, 0.0, 800, 600, &mut font, true, 1.0).is_none());
    assert!(ContextMenu::new(0.0, 0.0, 0, 600, &mut font, true, 1.0).is_none());
}

#[test]
fn hit_testing_respects_disabled_copy() {
    let enabled = menu(true);
    let disabled = menu(false);
    let first = enabled.items[0].rect;
    assert_eq!(
        enabled.action_at(center(first).0, center(first).1),
        Some(ContextMenuAction::Copy)
    );
    assert_eq!(disabled.action_at(center(first).0, center(first).1), None);
    let paste = enabled.items[1].rect;
    assert_eq!(
        enabled.action_at(center(paste).0, center(paste).1),
        Some(ContextMenuAction::Paste)
    );
    let select = enabled.items[2].rect;
    assert_eq!(
        enabled.action_at(center(select).0, center(select).1),
        Some(ContextMenuAction::SelectScreen)
    );
    let find = enabled.items[3].rect;
    assert_eq!(
        disabled.action_at(center(find).0, center(find).1),
        Some(ContextMenuAction::FindHistory)
    );
    assert_eq!(enabled.action_at(0.0, 0.0), None);
}

#[test]
fn paint_draws_panel_inside_bounds() {
    let menu = menu(true);
    let mut font = UiFont::system(13.0, 1.0);
    let mut canvas = Canvas::new(800, 600);
    let colors = ContextMenuColors {
        panel: Color::rgb(30, 30, 40),
        foreground: Color::rgb(230, 230, 230),
        muted: Color::rgb(120, 120, 120),
        accent: Color::rgb(196, 167, 231),
        shadow: Color::rgba(0, 0, 0, 130),
        border: Color::rgb(90, 90, 110),
    };
    menu.paint(
        &mut canvas,
        &mut font,
        colors,
        1.0,
        Some(ContextMenuAction::Paste),
    );
    assert_eq!(canvas.pixel(0, 0), Some(Color::TRANSPARENT));
    let panel = menu.panel();
    assert_eq!(
        canvas.pixel(panel.x + panel.width / 2, panel.y + 2),
        Some(colors.panel)
    );
}
