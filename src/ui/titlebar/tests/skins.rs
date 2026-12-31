// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{SkinDefinition, SkinId};

use super::super::{TitlebarButton, TitlebarGeometry, TitlebarHit};

#[test]
fn tiny_windows_never_overflow_button_rects() {
    let geometry = TitlebarGeometry::new(3, 32).expect("geometry");
    for button in TitlebarButton::ALL {
        let rect = geometry.button_rect(button);
        assert!(rect.x.saturating_add(rect.width) <= 3);
    }
    let skin =
        TitlebarGeometry::from_skin(3, 32, 0, SkinId::PowerShell, 1.0).expect("skin geometry");
    for button in TitlebarButton::ALL {
        let rect = skin.button_rect(button);
        assert!(rect.x.saturating_add(rect.width) <= 3);
    }
}

#[test]
fn skin_geometry_places_macos_controls_left_and_offsets_menu_bar() {
    let macos = TitlebarGeometry::from_skin(800, 28, 24, SkinId::MacOsTerminal, 1.0)
        .expect("macos geometry");
    let close = macos.button_rect(TitlebarButton::Close);
    assert!(close.x < 100);
    assert_eq!(close.y, 24 + (28 - close.height) / 2);
    assert!(macos.title_rect().width > 0);
    assert_eq!(macos.rect().y, 24);
    assert_eq!(
        macos.hit(f64::from(close.x) + 1.0, f64::from(close.y) + 1.0),
        TitlebarHit::Button(TitlebarButton::Close)
    );
    let kitty =
        TitlebarGeometry::from_skin(800, 32, 0, SkinId::Kitty, 1.0).expect("kitty geometry");
    assert!(kitty.button_rect(TitlebarButton::Close).x > 700);
}

#[test]
fn custom_definition_geometry_uses_its_controls() {
    let mut definition = SkinDefinition::from(SkinId::Kitty);
    definition.name = String::from("aurora");
    definition.titlebar.height = 40;
    definition.titlebar.controls.side = "left".parse().expect("left");
    definition.titlebar.controls.style = "dots".parse().expect("dots");
    let geometry =
        TitlebarGeometry::from_definition(800, 40, 0, &definition, 1.0).expect("geometry");
    assert!(geometry.button_rect(TitlebarButton::Close).x < 100);
    assert_eq!(geometry.rect().height, 40);
}
