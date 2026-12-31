// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame presentation entry points acquiring the swapchain texture.

use std::sync::atomic::Ordering;

use crate::effects::EffectFrame;
use crate::error::WindowError;

use super::super::scene::{FrameView, validate_view};
use super::state::GpuPresenter;

impl GpuPresenter {
    /// Uploads all visible views, composites the scene, runs active effects
    /// and presents the resulting view.
    pub fn present_views_with_frame(
        &mut self,
        views: &[FrameView<'_>],
        effect_frame: &EffectFrame,
    ) -> Result<(), WindowError> {
        if self.device_lost.load(Ordering::Relaxed) {
            return Err(WindowError::Graphics("GPU device lost".to_owned()));
        }
        for view in views {
            validate_view(view)?;
        }
        let frame = match self.surface.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.reconfigure();
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(WindowError::Graphics("surface validation error".to_owned()));
            }
        };
        let target_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.render_frame(views, effect_frame, &target_view)?;
        self.surface.queue.present(frame);
        Ok(())
    }
}
