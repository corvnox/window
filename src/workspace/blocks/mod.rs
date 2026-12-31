// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane command block history from OSC 133 shell marks.

mod actions;
mod block;
mod capture;
mod history;
mod navigate;
mod observe;
mod sanitize;

#[cfg(test)]
mod tests;

pub use actions::{BlockAction, block_actions};
pub use block::{Block, BlockSelection};
pub use capture::{capture_absolute_line, capture_range, cursor_absolute_line};
pub use history::BlockHistory;
