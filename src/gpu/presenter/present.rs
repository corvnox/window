// SPDX-License-Identifier: GPL-3.0-or-later

//! High-level frame presentation helpers.

use corvnox_types::Rgb8;

use crate::effects::EffectFrame;
use crate::error::WindowError;

use super::super::scene::{FrameLayer, FrameView, ViewId};
use super::state::GpuPresenter;

impl GpuPresenter {
    /// Uploads all visible views, composites the scene and presents it.
    pub fn present_views(&mut self, views: &[FrameView<'_>]) -> Result<(), WindowError> {
        self.present_views_with_frame(views, &EffectFrame::default())
    }

    /// Uploads one full-window RGB frame and presents it.
    pub fn present(&mut self, pixels: &[Rgb8], width: u32, height: u32) -> Result<(), WindowError> {
        let (window_w, window_h) = (self.surface.config.width, self.surface.config.height);
        let view = FrameView {
            id: ViewId::new(0),
            pixels,
            rgba: None,
            layer: FrameLayer::Content,
            width,
            height,
            x: 0,
            y: 0,
            w: window_w,
            h: window_h,
            dirty: true,
        };
        self.present_views(&[view])
    }
}
