// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame processing and encoded pass loop.

use std::num::NonZeroU64;

use crate::effects::runtime::frame::{EffectFrame, EffectOutput, FX_DATA_BYTES};

use super::constants::{SCRATCH_A, SCRATCH_B};
use super::effect_chain::EffectChain;
use super::encode::PassInput;
use super::offscreen_ops::copy_scratch;
use super::pass::PassResources;
use super::source::{Source, choose_target};

impl EffectChain {
    /// Runs the active groups inside `encoder`.
    ///
    /// Returns the scene view untouched when no group is active, otherwise the
    /// internal texture view holding the processed frame. The caller owns the
    /// command encoder submission; presentation of the returned view is also
    /// the caller's responsibility.
    pub fn process<'a>(
        &'a mut self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &'a wgpu::TextureView,
        frame: &EffectFrame,
    ) -> EffectOutput<'a> {
        self.tick(frame.now_ms);
        let plan = self.active_plan();
        if plan.is_empty() {
            return EffectOutput::Input(scene);
        }
        let resources = PassResources {
            device: &self.device,
            queue: &self.queue,
            layout: &self.bind_group_layout,
            sampler: &self.sampler,
            uniform_buffer: &self.uniform_buffer,
            offscreen: &self.offscreen,
            min_binding_size: NonZeroU64::new(FX_DATA_BYTES as u64),
            viewport: [self.width as f32, self.height as f32],
            frame,
        };
        let mut source = Source::Input;
        let mut slot: u32 = 0;
        let mut rendered_any = false;

        'passes: for entry in plan {
            let Some(pipeline) = self.pipelines.get(entry.pipeline_index) else {
                continue;
            };
            let Some(group) = pipeline.groups.get(entry.group_index) else {
                continue;
            };
            for shader in &group.shaders {
                if slot >= self.uniform_slots {
                    break 'passes;
                }
                let target = choose_target(group.output_texture, source);
                if source == Source::Chain(target) {
                    let copy_target = if target == SCRATCH_A {
                        SCRATCH_B
                    } else {
                        SCRATCH_A
                    };
                    copy_scratch(
                        encoder,
                        &self.offscreen,
                        target,
                        copy_target,
                        self.width,
                        self.height,
                    );
                    source = Source::Chain(copy_target);
                }
                let mut input = PassInput {
                    encoder: &mut *encoder,
                    scene,
                    progress: entry.progress,
                    elapsed_seconds: entry.elapsed_seconds,
                    slot,
                };
                resources.encode_shader(&mut input, shader, target, source);
                slot += 1;
                source = Source::Chain(target);
                rendered_any = true;
            }
        }

        match (rendered_any, source) {
            (true, Source::Chain(index)) => {
                EffectOutput::Chain(&self.offscreen.scratch[index].view)
            }
            _ => EffectOutput::Input(scene),
        }
    }
}
