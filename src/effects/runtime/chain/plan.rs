// SPDX-License-Identifier: GPL-3.0-or-later

//! Active group pass planning.

use super::effect_chain::EffectChain;

pub(super) struct PlanEntry {
    pub(super) pipeline_index: usize,
    pub(super) group_index: usize,
    pub(super) progress: f32,
    pub(super) elapsed_seconds: f32,
}

impl EffectChain {
    pub(super) fn active_plan(&self) -> Vec<PlanEntry> {
        let mut plan = Vec::new();
        for (pipeline_index, pipeline) in self.pipelines.iter().enumerate() {
            for active in pipeline.scheduler.active_group_states() {
                if let Some(group) = pipeline.groups.get(active.index)
                    && !group.shaders.is_empty()
                {
                    plan.push(PlanEntry {
                        pipeline_index,
                        group_index: active.index,
                        progress: active.progress,
                        elapsed_seconds: active.elapsed_seconds,
                    });
                }
            }
        }
        plan
    }
}
