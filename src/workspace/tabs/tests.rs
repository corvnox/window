// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::TabBehaviorConfig;
use crate::panes::Rect;

use super::*;

#[test]
fn rename_pin_reorder_and_color_helpers() {
    assert_eq!(sanitize_tab_title("  a\u{1b}[31m\u{200b}b  ", 64), "a[31mb");
    let config = TabBehaviorConfig::default();
    assert!(!can_close_tab(true, &config));
    assert!(can_close_tab(false, &config));
    assert!(toggle_pin(false));
    assert_eq!(move_tab_index(0, 2, 3, &[true, true, false], true), Some(1));
    assert_eq!(move_tab_index(2, 0, 3, &[true, true, false], true), None);
    assert_eq!(
        move_tab_index(1, 2, 3, &[true, false, false], true),
        Some(2)
    );
    assert_eq!(pin_index(&[true, false, true], 1), 2);

    let first = next_manual_color(None, true).expect("first");
    let mut current = Some(first);
    assert!(first.accent.is_some());
    for _ in 0..5 {
        current = next_manual_color(current, true);
    }
    assert_eq!(current, None);
    assert_eq!(next_manual_color(Some(first), false), None);
}

#[test]
fn quick_selector_navigation_and_pages() {
    let mut selector = QuickSelector::new(3);
    assert!(selector.toggle(4, 10));
    assert_eq!(selector.selected(10), 4);
    assert_eq!(selector.step(10, true), Some(5));
    assert_eq!(selector.step(10, false), Some(4));
    assert_eq!(selector.page_start(10), 3);
    selector.close();
    assert_eq!(selector.step(10, true), None);
}

#[test]
fn rename_input_sanitizes_and_commits() {
    let mut input = RenameInput::new(4);
    assert!(!input.insert('x'));
    input.start("T1");
    assert!(input.insert('!'));
    assert!(!input.insert('\u{7}'));
    assert!(input.insert('z'));
    assert!(!input.insert('x'));
    assert_eq!(input.buffer(), "T1!z");
    assert_eq!(input.commit().as_deref(), Some("T1!z"));
    assert!(!input.is_active());
    input.start("   ");
    assert_eq!(input.commit(), None);
}

#[test]
fn overflow_hit_and_quick_geometry() {
    let overflow = TabOverflow {
        scroll: 40,
        content_width: 300,
        viewport_width: 180,
        slot_width: 100,
    };
    assert_eq!(overflow.max_scroll(), 120);
    assert_eq!(overflow.clamp_scroll(999), 120);
    assert_eq!(overflow.tab_x(0), Some(-40));
    assert_eq!(overflow.tab_x(3), None);
    assert_eq!(overflow.hit(0.0, 10), None);
    assert_eq!(overflow.hit(50.0, 10), Some(0));
    assert_eq!(overflow.hit(120.0, 10), Some(1));
    let (layout, rows) = quick_selector_layout(Rect::new(10, 30, 200, 36), (300, 200), 10).unwrap();
    assert_eq!(rows, 8);
    assert_eq!(layout.visible_rows, 8);
    assert!(layout.panel.y + layout.panel.height <= 200);
    assert!(quick_selector_layout(Rect::new(0, 0, 100, 20), (300, 200), 0).is_none());
}

#[test]
fn detach_plan_builds_bounded_command() {
    let plan =
        plan_detach("/usr/bin/window", Some(std::path::Path::new("/tmp/w.conf"))).expect("plan");
    assert_eq!(plan.program, "/usr/bin/window");
    assert_eq!(plan.args, ["--detached-tab", "--config", "/tmp/w.conf"]);
    let command = plan.command();
    assert_eq!(command.get_program(), "/usr/bin/window");
    assert!(plan_detach("", None).is_none());
    let bad = std::path::Path::new("/tmp/\u{1}.conf");
    assert!(plan_detach("/usr/bin/window", Some(bad)).is_none());
}
