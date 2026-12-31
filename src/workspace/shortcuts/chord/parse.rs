// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut chord string parsing and function-key mapping.

use winit::keyboard::NamedKey;

use super::key::ChordKey;
use super::model::Chord;

/// Parses a chord like `Ctrl+Shift+Y`, `F2`, `Alt+PageUp`.
pub fn parse_chord(text: &str) -> Result<Chord, String> {
    let mut chord = Chord {
        ctrl: false,
        alt: false,
        shift: false,
        super_key: false,
        key: ChordKey::Char(' '),
    };
    let parts: Vec<&str> = text.split('+').map(str::trim).collect();
    if parts.is_empty() || parts.iter().any(|part| part.is_empty()) {
        return Err(format!("invalid shortcut chord {text:?}"));
    }
    let (key_part, modifiers) = parts.split_last().ok_or_else(|| "empty chord".to_owned())?;
    for modifier in modifiers {
        match modifier.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => chord.ctrl = true,
            "alt" | "option" => chord.alt = true,
            "shift" => chord.shift = true,
            "super" | "meta" | "logo" => chord.super_key = true,
            other => return Err(format!("unknown shortcut modifier {other:?}")),
        }
    }
    chord.key = parse_key(key_part)?;
    Ok(chord)
}

fn parse_key(text: &str) -> Result<ChordKey, String> {
    let lower = text.to_ascii_lowercase();
    let key = match lower.as_str() {
        "enter" | "return" => ChordKey::Enter,
        "tab" => ChordKey::Tab,
        "backspace" => ChordKey::Backspace,
        "delete" | "del" => ChordKey::Delete,
        "escape" | "esc" => ChordKey::Escape,
        "space" => ChordKey::Space,
        "up" => ChordKey::Up,
        "down" => ChordKey::Down,
        "left" => ChordKey::Left,
        "right" => ChordKey::Right,
        "pageup" | "pgup" => ChordKey::PageUp,
        "pagedown" | "pgdn" => ChordKey::PageDown,
        "home" => ChordKey::Home,
        "end" => ChordKey::End,
        _ if lower.starts_with('f') && lower.len() <= 3 => {
            let number: u8 = lower[1..]
                .parse()
                .map_err(|_| format!("invalid key {text:?}"))?;
            if (1..=35).contains(&number) {
                ChordKey::Function(number)
            } else {
                return Err(format!("invalid function key {text:?}"));
            }
        }
        _ => {
            let mut chars = text.chars();
            let ch = chars.next().ok_or_else(|| "empty key".to_owned())?;
            if chars.next().is_some() || ch.is_control() {
                return Err(format!("invalid key {text:?}"));
            }
            ChordKey::Char(ch)
        }
    };
    Ok(key)
}

pub(super) fn function_number(named: NamedKey) -> Option<u8> {
    let number = match named {
        NamedKey::F1 => 1,
        NamedKey::F2 => 2,
        NamedKey::F3 => 3,
        NamedKey::F4 => 4,
        NamedKey::F5 => 5,
        NamedKey::F6 => 6,
        NamedKey::F7 => 7,
        NamedKey::F8 => 8,
        NamedKey::F9 => 9,
        NamedKey::F10 => 10,
        NamedKey::F11 => 11,
        NamedKey::F12 => 12,
        _ => return None,
    };
    Some(number)
}
