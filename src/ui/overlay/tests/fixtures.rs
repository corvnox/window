// SPDX-License-Identifier: GPL-3.0-or-later

use crate::input::UiKey;
use crate::ui::{OverlayOutcome, OverlayState};

pub(super) fn typed(overlay: &mut OverlayState, text: &str) -> OverlayOutcome {
    let mut outcome = OverlayOutcome::Handled;
    for ch in text.chars() {
        outcome = overlay.handle_key(UiKey::Char(ch));
    }
    outcome
}
