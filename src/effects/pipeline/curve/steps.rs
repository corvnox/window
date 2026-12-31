// SPDX-License-Identifier: GPL-3.0-or-later

//! Step easing parsing and evaluation.

use crate::effects::pipeline::types::{Curve, MAX_STEP_COUNT, StepPosition};

pub(super) fn parse_steps(args: &str) -> Result<Curve, String> {
    let parts: Vec<&str> = args.split(',').collect();
    if parts.is_empty() || parts.len() > 2 {
        return Err("steps expects a count and an optional position".to_owned());
    }
    let count = parts[0]
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("invalid step count '{}'", parts[0].trim()))?;
    if count == 0 || count > MAX_STEP_COUNT {
        return Err(format!("step count must be in 1..={MAX_STEP_COUNT}"));
    }
    let position = match parts.get(1).map(|part| part.trim()) {
        None | Some("end") | Some("jump-end") => StepPosition::JumpEnd,
        Some("start") | Some("jump-start") => StepPosition::JumpStart,
        Some(other) => {
            return Err(format!(
                "step position must be start, end, jump-start or jump-end, got '{other}'"
            ));
        }
    };
    Ok(Curve::Steps { count, position })
}

pub(super) fn steps_eval(t: f32, count: u32, position: StepPosition) -> f32 {
    let count = f32::from(u16::try_from(count.max(1)).unwrap_or(u16::MAX));
    match position {
        StepPosition::JumpStart => {
            let value = (t * count).ceil() / count;
            if t <= 0.0 { 0.0 } else { value.min(1.0) }
        }
        StepPosition::JumpEnd => {
            if t >= 1.0 {
                1.0
            } else {
                (t * count).floor() / count
            }
        }
    }
}
