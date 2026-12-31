// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar control button model.

/// Interactive button drawn on the custom titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarButton {
    /// Minimize the window.
    Minimize,
    /// Toggle maximize/restore.
    Maximize,
    /// Close the window.
    Close,
}

impl TitlebarButton {
    /// Buttons in canonical order.
    pub const ALL: [Self; 3] = [Self::Minimize, Self::Maximize, Self::Close];

    /// Accessible name for the button.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Minimize => "Minimize",
            Self::Maximize => "Maximize",
            Self::Close => "Close",
        }
    }

    /// ASCII icon rendered with the bitmap UI font.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Minimize => "_",
            Self::Maximize => "[]",
            Self::Close => "X",
        }
    }

    pub(super) fn from_skin(button: corvnox_skins::TitlebarButton) -> Self {
        match button {
            corvnox_skins::TitlebarButton::Minimize => Self::Minimize,
            corvnox_skins::TitlebarButton::Maximize => Self::Maximize,
            corvnox_skins::TitlebarButton::Close => Self::Close,
        }
    }
}
