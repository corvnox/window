// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe shell/terminfo asset installer action (embedded session assets only).

mod model;

#[cfg(test)]
mod tests;

pub use model::{ShellInstallSummary, install_shell_integration};
