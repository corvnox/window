// SPDX-License-Identifier: GPL-3.0-or-later

//! Scene composition orchestration returning the final texture view.

use crate::error::WindowError;

use super::super::scene::{FrameView, TEXTURE_FORMAT};
use super::color::premultiplied_background;
use super::output::SceneOutput;
use super::params::SceneParams;
use super::state::Compositor;

impl Compositor {
    /// Renders all visible views into the offscreen scene and returns the
    /// final scene/chrome composition view.
    ///
    /// The command encoder is left open for the caller to record effect passes
    /// and the final present pass before submitting.
    pub fn render_scene<'a>(
        &'a mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        views: &[FrameView<'_>],
        params: &SceneParams,
    ) -> Result<SceneOutput<'a>, WindowError> {
        let width = params.width.max(1);
        let height = params.height.max(1);
        self.frame_index = self.frame_index.wrapping_add(1);
        let any_chrome = self.upload_views(device, queue, views);
        let clear = premultiplied_background(params.background, params.background_alpha);
        let use_glass = params.glass && any_chrome;
        self.ensure_targets(device, width, height, use_glass);
        self.render_scene_pass(encoder, clear, use_glass, width, height)?;
        if use_glass {
            self.compose_glass(device, encoder, width, height)?;
        }
        let target = if use_glass {
            self.composite.as_ref()
        } else {
            self.scene.as_ref()
        }
        .ok_or_else(|| WindowError::Graphics("scene output target missing".to_owned()))?;
        Ok(SceneOutput {
            view: &target.view,
            texture: &target.texture,
            generation: target.generation,
            width,
            height,
            format: TEXTURE_FORMAT,
            glass_applied: use_glass,
            chrome_present: any_chrome,
        })
    }
}
