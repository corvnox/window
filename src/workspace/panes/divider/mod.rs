// SPDX-License-Identifier: GPL-3.0-or-later

//! Divider handle model and geometry.

mod compute;
mod handle;
mod hit;

pub use compute::divider_handles;
pub use handle::{DividerDrag, DividerHandle, drag_ratio};
pub use hit::hit_divider;
