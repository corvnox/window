// SPDX-License-Identifier: GPL-3.0-or-later

//! Compiled pipeline and group state.

use crate::effects::pipeline::OutputTexture;
use crate::effects::scheduler::Scheduler;

pub(super) struct CompiledShader {
    pub(super) pipeline: wgpu::RenderPipeline,
}

pub(super) struct CompiledGroup {
    pub(super) output_texture: OutputTexture,
    pub(super) shaders: Vec<CompiledShader>,
}

pub(super) struct CompiledPipeline {
    #[allow(dead_code)]
    pub(super) name: String,
    pub(super) groups: Vec<CompiledGroup>,
    pub(super) scheduler: Scheduler,
}
