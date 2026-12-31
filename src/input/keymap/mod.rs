// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure winit-to-terminal key mapping with unit tests.

mod mapping;
mod named;

pub use mapping::{map_key_event, modifiers};

#[cfg(test)]
mod tests;
