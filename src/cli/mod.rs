// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line parsing for the window host.

mod help;
mod options;
mod parse;

pub use options::CliOptions;

#[cfg(test)]
mod tests;
