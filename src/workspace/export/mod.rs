// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded sanitized scrollback text export.

mod text;
mod write;

#[cfg(test)]
mod tests;

pub use text::{sanitize_export, screen_text};
pub use write::{default_export_path, write_export};
