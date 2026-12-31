// SPDX-License-Identifier: GPL-3.0-or-later

//! Configurable shortcut override parsing and resolution.

mod chord;
mod map;

#[cfg(test)]
mod tests;

pub use chord::{Chord, ChordKey, parse_chord};
pub use map::ShortcutMap;
