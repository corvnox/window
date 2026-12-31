// SPDX-License-Identifier: GPL-3.0-or-later

//! Conventional Linux desktop shortcuts mapped to host actions.

mod character;
mod extended;
mod modifiers;
mod named;
mod physical;
mod resolve;

pub use resolve::resolve;

#[cfg(test)]
mod tests;
