// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU compositing and presentation.
//!
//! [`Compositor`] renders straight-alpha [`FrameView`] layers into an offscreen
//! premultiplied RGBA scene (`Rgba8UnormSrgb`), optionally blurring the scene
//! under translucent chrome for internal glass. [`Compositor::render_scene`]
//! returns a [`SceneOutput`] view that is the insertion point for post-effect
//! chains; [`GpuPresenter`] owns the wgpu surface and runs the final present
//! pass applying global opacity and surface alpha-mode conversion.

mod compositor;
mod material;
mod presenter;
mod scene;

pub use compositor::{Compositor, SceneOutput, SceneParams};
pub use material::{
    MaterialLog, MaterialState, glass_for_config, material_request, window_needs_transparency,
};
pub use presenter::GpuPresenter;
pub use scene::{FrameLayer, FrameView, ViewId};
