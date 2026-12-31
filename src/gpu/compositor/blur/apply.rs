// SPDX-License-Identifier: GPL-3.0-or-later

//! Ping-pong blur passes applied to the sharp scene target.

use crate::error::WindowError;

use super::super::target::{RenderTarget, ensure_target};
use super::chain::BlurChain;
use super::pass::run_pass;

impl BlurChain {
    /// Blurs `source` into the internal ping-pong targets and returns the
    /// final blurred target.
    pub(crate) fn apply<'a>(
        &'a mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &RenderTarget,
    ) -> Result<&'a RenderTarget, WindowError> {
        let (width, height) = (source.width.max(1), source.height.max(1));
        ensure_target(
            &mut self.a,
            device,
            &self.layout,
            &self.sampler,
            "window blur target a",
            width,
            height,
        );
        ensure_target(
            &mut self.b,
            device,
            &self.layout,
            &self.sampler,
            "window blur target b",
            width,
            height,
        );
        let a = self
            .a
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("blur target missing".to_owned()))?;
        let b = self
            .b
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("blur target missing".to_owned()))?;

        run_pass(
            encoder,
            &self.pipeline,
            &a.view,
            &source.bind_group,
            &self.dir_h,
        );
        run_pass(encoder, &self.pipeline, &b.view, &a.bind_group, &self.dir_v);
        if self.passes >= 2 {
            run_pass(encoder, &self.pipeline, &a.view, &b.bind_group, &self.dir_h);
            run_pass(encoder, &self.pipeline, &b.view, &a.bind_group, &self.dir_v);
        }
        Ok(b)
    }
}
