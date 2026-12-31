// SPDX-License-Identifier: GPL-3.0-or-later

//! Chain lifecycle, event forwarding and scheduling queries.

use crate::effects::pipeline::Event;

use super::effect_chain::EffectChain;
use super::offscreen::OffscreenSet;
use super::offscreen_ops::clear_offscreens;

impl EffectChain {
    /// Recreates the offscreen textures for a new size and clears them.
    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        let offscreen = OffscreenSet::new(&self.device, self.format, width, height);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("corvnox effects resize"),
            });
        clear_offscreens(&mut encoder, &offscreen);
        self.queue.submit(Some(encoder.finish()));
        self.offscreen = offscreen;
    }

    /// Forwards an animation event to every loaded pipeline scheduler.
    pub fn handle_event(&mut self, now_ms: u64, event: &Event) {
        for pipeline in &mut self.pipelines {
            pipeline.scheduler.handle_event(now_ms, event);
        }
    }

    /// Advances all schedulers to `now_ms`; returns whether anything is active.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        let mut active = false;
        for pipeline in &mut self.pipelines {
            active |= pipeline.scheduler.tick(now_ms);
        }
        active
    }

    /// Whether any group is currently active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.pipelines
            .iter()
            .any(|pipeline| pipeline.scheduler.is_active())
    }

    /// Earliest deadline across all schedulers (frame step or auto-stop).
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        let mut next: Option<u64> = None;
        for pipeline in &self.pipelines {
            if let Some(deadline) = pipeline.scheduler.next_deadline_ms() {
                next = Some(match next {
                    Some(current) => current.min(deadline),
                    None => deadline,
                });
            }
        }
        next
    }
}
