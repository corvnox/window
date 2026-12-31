// SPDX-License-Identifier: GPL-3.0-or-later

//! Character-key shortcuts for Ctrl+Shift and Ctrl+Alt bindings.

use winit::keyboard::{ModifiersState, PhysicalKey};

use super::super::actions::Action;
use super::modifiers::{ctrl_alt, ctrl_shift};
use super::physical::resolve_physical;

pub(super) fn resolve_character(
    text: &str,
    physical: PhysicalKey,
    mods: ModifiersState,
) -> Option<Action> {
    if ctrl_alt(mods) {
        let ch = text.chars().next()?.to_ascii_lowercase();
        return match ch {
            ']' | '}' => Some(Action::NextSkin),
            '[' | '{' => Some(Action::PreviousSkin),
            'h' => Some(Action::ToggleTitlebar),
            't' => Some(Action::ToggleTabBar),
            'm' => Some(Action::ToggleMenuBar),
            's' => Some(Action::ToggleStatusBar),
            'b' => Some(Action::ToggleSidebar),
            _ => None,
        };
    }
    if !ctrl_shift(mods) {
        return None;
    }
    let ch = text.chars().next()?.to_ascii_lowercase();
    match ch {
        'q' => Some(Action::Quit),
        't' => Some(Action::NewTab),
        'w' => Some(Action::CloseTab),
        'c' => Some(Action::CopyScreen),
        'f' => Some(Action::FindHistory),
        'v' => Some(Action::PasteClipboard),
        '=' | '+' => Some(Action::ZoomIn),
        '-' | '_' => Some(Action::ZoomOut),
        '0' | ')' => Some(Action::ZoomReset),
        'd' => Some(Action::SplitVertical),
        'e' => Some(Action::SplitHorizontal),
        'x' => Some(Action::ClosePane),
        ']' | '}' => Some(Action::FocusNextPane),
        '[' | '{' => Some(Action::FocusPreviousPane),
        'p' => Some(Action::TogglePalette),
        ',' | '<' => Some(Action::OpenSettings),
        _ if ch.is_ascii_alphabetic() => None,
        _ => resolve_physical(physical, mods),
    }
}
