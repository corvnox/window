// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared fullscreen pipelines for offscreen view, glass and blur passes.

mod glass;
mod layout;
mod view;

pub(crate) use glass::create_glass_pipeline;
pub(crate) use layout::{TARGET_FORMAT, texture_layout, uniform_layout};
pub(crate) use view::create_view_pipeline;
