// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut chord model and parser.

mod key;
mod model;
mod parse;

pub use key::ChordKey;
pub use model::Chord;
pub use parse::parse_chord;
