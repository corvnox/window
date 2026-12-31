// SPDX-License-Identifier: GPL-3.0-or-later

//! Group construction buffer and finalisation.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{
    AnimationConfig, Curve, Event, Group, OutputTexture, ReverseMode, StopCondition,
};
use crate::effects::vars::VarMap;

#[derive(Default)]
pub(super) struct GroupBuilder {
    pub(super) start_line: usize,
    pub(super) shaders: Option<Vec<String>>,
    pub(super) vars: VarMap,
    pub(super) start_events: Option<Vec<Event>>,
    pub(super) stop: Option<StopCondition>,
    pub(super) step_ms: Option<u32>,
    pub(super) curve: Option<Curve>,
    pub(super) toggle_events: Option<Vec<Event>>,
    pub(super) duration_ms: Option<u32>,
    pub(super) reverse: Option<ReverseMode>,
    pub(super) loops: Option<u32>,
    pub(super) attach_line: Option<usize>,
    pub(super) attach_seen: bool,
    pub(super) output_texture: Option<OutputTexture>,
}

impl GroupBuilder {
    pub(super) fn new(start_line: usize) -> Self {
        Self {
            start_line,
            ..Self::default()
        }
    }

    pub(super) fn finish(self, line_no: usize, groups_before: usize) -> Result<Group, EffectError> {
        let shaders = self.shaders.ok_or_else(|| EffectError::Syntax {
            line: line_no,
            message: "group requires a shaders directive".to_owned(),
        })?;
        if shaders.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "shaders directive must list at least one shader".to_owned(),
            });
        }
        if let Some(attach_line) = self.attach_line
            && groups_before == 0
        {
            return Err(EffectError::InvalidValue {
                line: attach_line,
                field: "attach",
                message: "the first group cannot attach to a previous group".to_owned(),
            });
        }
        Ok(Group {
            shaders,
            vars: self.vars,
            animation: AnimationConfig {
                start_events: self.start_events.unwrap_or_default(),
                stop: self.stop.unwrap_or_default(),
                step_ms: self.step_ms,
                curve: self.curve.unwrap_or_default(),
                toggle_events: self.toggle_events.unwrap_or_default(),
                duration_ms: self.duration_ms,
                reverse: self.reverse.unwrap_or_default(),
                loops: self.loops.unwrap_or(1),
            },
            attach: self.attach_seen,
            output_texture: self.output_texture.unwrap_or_default(),
        })
    }
}
