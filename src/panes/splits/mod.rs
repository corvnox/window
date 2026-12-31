// SPDX-License-Identifier: GPL-3.0-or-later

//! Split, close and resize operations on the pane tree.

mod close;
mod resize;
mod resize_active;
mod split;

pub use split::{MAX_SPLIT_RATIO, MIN_SPLIT_RATIO, normalize_ratio};

#[cfg(test)]
mod tests;
