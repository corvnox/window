// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{TitlebarButton, TitlebarGeometry, TitlebarHit};

#[test]
fn geometry_rejects_hidden_bar_and_clamps_buttons() {
    assert_eq!(TitlebarGeometry::new(0, 32), None);
    assert_eq!(TitlebarGeometry::new(800, 0), None);
    let narrow = TitlebarGeometry::new(2, 32).expect("narrow geometry");
    assert_eq!(narrow.button_rect(TitlebarButton::Minimize).width, 0);
    let geometry = TitlebarGeometry::new(800, 32).expect("geometry");
    assert_eq!(geometry.button_rect(TitlebarButton::Close).x, 768);
    assert_eq!(geometry.button_rect(TitlebarButton::Maximize).x, 736);
    assert_eq!(geometry.button_rect(TitlebarButton::Minimize).x, 704);
    assert_eq!(geometry.title_rect().width, 704);
    assert_eq!(geometry.buttons().len(), 3);
    for button in TitlebarButton::ALL {
        assert!(!button.label().is_empty());
        assert!(!button.icon().is_empty());
    }
}

#[test]
fn hit_test_distinguishes_buttons_drag_and_outside() {
    let geometry = TitlebarGeometry::new(800, 32).expect("geometry");
    assert_eq!(geometry.hit(10.0, 10.0), TitlebarHit::Drag);
    assert_eq!(geometry.hit(700.0, 31.9), TitlebarHit::Drag);
    assert_eq!(
        geometry.hit(720.0, 5.0),
        TitlebarHit::Button(TitlebarButton::Minimize)
    );
    assert_eq!(
        geometry.hit(750.0, 20.0),
        TitlebarHit::Button(TitlebarButton::Maximize)
    );
    assert_eq!(
        geometry.hit(768.0, 0.0),
        TitlebarHit::Button(TitlebarButton::Close)
    );
    assert_eq!(geometry.hit(10.0, 32.0), TitlebarHit::Outside);
    assert_eq!(geometry.hit(-1.0, 10.0), TitlebarHit::Outside);
    assert_eq!(geometry.hit(f64::NAN, 10.0), TitlebarHit::Outside);
    assert!(!geometry.contains(10.0, 40.0));
    assert!(geometry.contains(10.0, 10.0));
}
