// SPDX-License-Identifier: GPL-3.0-or-later

//! Overlay key-press outcome.

use crate::config::WindowConfig;
use crate::input::Action;

/// What the event loop should do after an overlay key press.
///
/// `ApplyConfig` carries the complete committed config by value; the size
/// difference between variants is intentional.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum OverlayOutcome {
    /// No overlay is open; the key belongs to shortcuts/terminal input.
    Ignored,
    /// The overlay consumed the key and only needs a redraw.
    Handled,
    /// Close the palette/open state as done by the overlay and apply `action`.
    ApplyAction(Action),
    /// Commit the settings draft and apply it live.
    ApplyConfig(WindowConfig),
    /// Confirmed unsafe paste: send this clipboard text to the active PTY.
    ConfirmPaste(String),
}
