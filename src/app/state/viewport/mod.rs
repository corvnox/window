// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback viewport offsets per pane.

mod anchor;
mod state;
mod tab;
mod wheel;

#[cfg(test)]
mod tests;

pub(crate) use anchor::adjust_pane_offset;
