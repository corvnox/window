// SPDX-License-Identifier: GPL-3.0-or-later

//! Cached GPU textures and views uploaded from software panes and chrome.

pub mod cache;
pub mod frame;

pub use cache::{is_visible, validate_view};
pub use frame::{FrameLayer, FrameView, TEXTURE_FORMAT, ViewId};
