// SPDX-License-Identifier: GPL-3.0-or-later

//! Cached GPU textures and views uploaded from software panes and chrome.

pub mod cache;
pub mod frame;

pub use cache::{is_visible, validate_view};
pub use frame::{FrameLayer, FrameView, ViewId};

/// Format used for uploaded view textures and offscreen scene targets.
pub const TEXTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
