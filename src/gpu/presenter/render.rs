// SPDX-License-Identifier: GPL-3.0-or-later

//! Scene composition, effects processing and swapchain submission.

use crate::effects::{EffectFrame, EffectOutput};
use crate::error::WindowError;

use super::super::compositor::SceneParams;
use super::super::scene::FrameView;
use super::state::GpuPresenter;

/// Cache key prefix for effect-chain views passed to the present pass.
const EFFECT_VIEW_KEY: u64 = 1 << 63;

impl GpuPresenter {
    pub(super) fn render_frame(
        &mut self,
        views: &[FrameView<'_>],
        effect_frame: &EffectFrame,
        target_view: &wgpu::TextureView,
    ) -> Result<(), WindowError> {
        let params = SceneParams {
            width: self.surface.config.width,
            height: self.surface.config.height,
            background: self.background,
            background_alpha: self.effective_background_opacity,
            glass: self.glass_enabled(),
        };
        let mut encoder =
            self.surface
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("window frame"),
                });
        let output = self.compositor.render_scene(
            &self.surface.device,
            &self.surface.queue,
            &mut encoder,
            views,
            &params,
        )?;
        match self
            .effects
            .process(&mut encoder, output.view, effect_frame)
        {
            Some(EffectOutput::Chain(view)) => {
                self.effect_frame_index = self.effect_frame_index.wrapping_add(1);
                let cache_key = EFFECT_VIEW_KEY | self.effect_frame_index;
                self.present_pass.present_view(
                    &self.surface.device,
                    &mut encoder,
                    view,
                    cache_key,
                    target_view,
                )?;
            }
            _ => {
                self.present_pass.present(
                    &self.surface.device,
                    &mut encoder,
                    &output,
                    target_view,
                )?;
            }
        }
        self.surface.queue.submit(Some(encoder.finish()));
        Ok(())
    }
}
