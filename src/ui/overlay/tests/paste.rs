// SPDX-License-Identifier: GPL-3.0-or-later

use crate::clipboard::PasteRisk;
use crate::input::UiKey;
use crate::ui::{OverlayOutcome, OverlayState};

#[test]
fn paste_confirmation_enter_or_y_confirms_and_esc_or_n_cancels() {
    let risk = PasteRisk::assess("a\nb");
    let mut overlay = OverlayState::new();
    overlay.open_paste_confirm("a\nb".to_owned(), risk);
    assert!(overlay.paste_open());
    assert!(overlay.is_open());
    assert_eq!(
        overlay.handle_key(UiKey::Char('x')),
        OverlayOutcome::Handled
    );
    assert!(overlay.paste_open());
    assert_eq!(
        overlay.handle_key(UiKey::Enter),
        OverlayOutcome::ConfirmPaste("a\nb".to_owned())
    );
    assert!(!overlay.paste_open());

    overlay.open_paste_confirm("a\rb".to_owned(), PasteRisk::assess("a\rb"));
    assert_eq!(
        overlay.handle_key(UiKey::Char('y')),
        OverlayOutcome::ConfirmPaste("a\rb".to_owned())
    );
    overlay.open_paste_confirm("\u{1b}".to_owned(), PasteRisk::assess("\u{1b}"));
    assert_eq!(overlay.handle_key(UiKey::Escape), OverlayOutcome::Handled);
    assert!(!overlay.paste_open());
    overlay.open_paste_confirm("x\ny".to_owned(), PasteRisk::assess("x\ny"));
    assert_eq!(
        overlay.handle_key(UiKey::Char('n')),
        OverlayOutcome::Handled
    );
    assert!(!overlay.paste_open());
    overlay.open_paste_confirm("x\ny".to_owned(), PasteRisk::assess("x\ny"));
    assert_eq!(
        overlay.handle_key(UiKey::Char('Y')),
        OverlayOutcome::ConfirmPaste("x\ny".to_owned())
    );
}
