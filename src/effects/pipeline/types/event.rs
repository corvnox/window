// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation event tokens.

use std::fmt;

/// Animation trigger event.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    /// The cursor trail moved.
    CursorTrailMove,
    /// The terminal bell rang.
    Bell,
    /// The window gained focus.
    FocusIn,
    /// The window lost focus.
    FocusOut,
    /// User defined event `user:<name>`.
    User(String),
}

/// Maximum length of a `user:<name>` event name.
pub const MAX_USER_EVENT_LEN: usize = 64;

impl Event {
    /// Parses an event token.
    pub fn parse(token: &str) -> Result<Self, String> {
        match token {
            "cursor-trail-move" => Ok(Self::CursorTrailMove),
            "bell" => Ok(Self::Bell),
            "focus-in" => Ok(Self::FocusIn),
            "focus-out" => Ok(Self::FocusOut),
            other => {
                let Some(name) = other.strip_prefix("user:") else {
                    return Err(
                        "expected cursor-trail-move, bell, focus-in, focus-out or user:<name>"
                            .to_owned(),
                    );
                };
                if name.is_empty() {
                    return Err("user event name must not be empty".to_owned());
                }
                if name.chars().count() > MAX_USER_EVENT_LEN {
                    return Err(format!(
                        "user event name exceeds {MAX_USER_EVENT_LEN} characters"
                    ));
                }
                if !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
                {
                    return Err(
                        "user event name accepts only ASCII letters, digits, '_', '-' and '.'"
                            .to_owned(),
                    );
                }
                Ok(Self::User(name.to_owned()))
            }
        }
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CursorTrailMove => f.write_str("cursor-trail-move"),
            Self::Bell => f.write_str("bell"),
            Self::FocusIn => f.write_str("focus-in"),
            Self::FocusOut => f.write_str("focus-out"),
            Self::User(name) => write!(f, "user:{name}"),
        }
    }
}
