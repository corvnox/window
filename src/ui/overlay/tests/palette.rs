// SPDX-License-Identifier: GPL-3.0-or-later

use crate::input::{Action, UiKey};
use crate::ui::{OverlayOutcome, OverlayState};

use super::fixtures::typed;

#[test]
fn palette_typing_navigation_and_execution_routes_actions() {
    let mut overlay = OverlayState::new();
    overlay.toggle_palette();
    typed(&mut overlay, "zoom out");
    assert_eq!(
        overlay.handle_key(UiKey::Enter),
        OverlayOutcome::ApplyAction(Action::ZoomOut)
    );
    assert!(!overlay.palette_open());

    overlay.toggle_palette();
    typed(&mut overlay, "tabx");
    overlay.handle_key(UiKey::Backspace);
    assert_eq!(overlay.palette.query, "tab");
    overlay.handle_key(UiKey::Down);
    assert_eq!(
        overlay.handle_key(UiKey::Enter),
        OverlayOutcome::ApplyAction(Action::CloseTab)
    );
    overlay.toggle_palette();
    typed(&mut overlay, "tab");
    assert_eq!(
        overlay.handle_key(UiKey::Enter),
        OverlayOutcome::ApplyAction(Action::NewTab)
    );

    overlay.toggle_palette();
    typed(&mut overlay, "command");
    assert_eq!(overlay.handle_key(UiKey::Enter), OverlayOutcome::Handled);
    assert!(!overlay.palette_open());

    overlay.toggle_palette();
    typed(&mut overlay, "no-such");
    assert_eq!(overlay.handle_key(UiKey::Enter), OverlayOutcome::Handled);
    assert!(overlay.palette_open());
    overlay.handle_key(UiKey::Escape);
    assert!(!overlay.palette_open());
}
