// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen scene compositor: panes, optional chrome and internal glass.
//!
//! Rendering happens in three isolated stages:
//!
//! 1. Scene pass clears the offscreen `Rgba8UnormSrgb` target with the theme
//!    background premultiplied by the background opacity and draws straight-
//!    alpha [`super::scene::FrameView`] layers with `One / OneMinusSrcAlpha`
//!    blending.
//! 2. Chrome pass (only when glass is active) accumulates translucent chrome
//!    into its own premultiplied target.
//! 3. Glass pass blurs the sharp scene, mixes sharp and blurred backdrops by
//!    chrome coverage, and composites chrome over the result.
//!
//! [`Compositor::render_scene`] returns [`SceneOutput`], a stable texture view
//! of the final scene/chrome composition. Effect chains can consume that view
//! before handing the result to the presenter pass.

mod blur;
mod chrome_pass;
mod color;
mod draw;
mod glass_pass;
mod output;
mod params;
mod pipeline;
mod prepare;
mod render;
mod sampler;
mod scene_pass;
mod state;
mod target;

#[cfg(test)]
mod tests;

pub use output::SceneOutput;
pub use params::SceneParams;
pub use state::Compositor;
