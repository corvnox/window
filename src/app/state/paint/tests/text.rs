// SPDX-License-Identifier: GPL-3.0-or-later

//! Text fitting tests.

use crate::ui::UiFont;

use super::super::text::fit_text;

#[test]
fn fit_text_shortens_with_ellipsis() {
    let mut font = UiFont::system(13.0, 1.0);
    let text = "A very long command label that cannot fit";
    let wide = fit_text(&mut font, text, 10_000);
    assert_eq!(wide, text);
    let narrow = fit_text(&mut font, text, 60);
    assert!(narrow.ends_with('…'));
    assert!(font.measure(&narrow) <= 60);
    assert_eq!(fit_text(&mut font, text, 0), "");
}
