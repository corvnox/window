// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric timing directives: step, duration and loops.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{MAX_ANIMATION_STEP_MS, MAX_DURATION_MS, MAX_LOOPS};

use super::parser::Parser;
use super::tokens::{parse_ms_nonzero, parse_single_u32};

impl Parser {
    pub(super) fn group_step(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let ms = parse_single_u32(rest, line_no, "animation_step")?;
        let ms = parse_ms_nonzero(ms, line_no, "animation_step", MAX_ANIMATION_STEP_MS)?;
        let group = self.group_mut(line_no, "animation_step")?;
        if group.step_ms.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_step directive".to_owned(),
            });
        }
        group.step_ms = Some(ms);
        Ok(())
    }

    pub(super) fn group_duration(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let ms = parse_single_u32(rest, line_no, "animation_duration")?;
        let ms = parse_ms_nonzero(ms, line_no, "animation_duration", MAX_DURATION_MS)?;
        let group = self.group_mut(line_no, "animation_duration")?;
        if group.duration_ms.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_duration directive".to_owned(),
            });
        }
        group.duration_ms = Some(ms);
        Ok(())
    }

    pub(super) fn group_loops(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let loops = parse_single_u32(rest, line_no, "animation_loops")?;
        if loops > MAX_LOOPS {
            return Err(EffectError::InvalidValue {
                line: line_no,
                field: "animation_loops",
                message: format!("expected 0..={MAX_LOOPS}, got {loops}"),
            });
        }
        let group = self.group_mut(line_no, "animation_loops")?;
        if group.loops.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_loops directive".to_owned(),
            });
        }
        group.loops = Some(loops);
        Ok(())
    }
}
