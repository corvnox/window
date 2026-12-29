// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation curve parsing and evaluation.

use crate::effects::pipeline::types::{Curve, MAX_STEP_COUNT, StepPosition};

impl Curve {
    /// Parses one `animation_curve` value.
    pub fn parse(input: &str) -> Result<Self, String> {
        let token = input.trim();
        match token {
            "linear" => Ok(Self::Linear),
            "ease" => Ok(Self::Ease),
            "ease-in" => Ok(Self::EaseIn),
            "ease-out" => Ok(Self::EaseOut),
            "ease-in-out" => Ok(Self::EaseInOut),
            "step-start" => Ok(Self::StepStart),
            "step-end" => Ok(Self::StepEnd),
            _ => {
                if let Some(args) = function_args(token, "cubic-bezier") {
                    parse_cubic_bezier(args).map(|c| Self::CubicBezier {
                        x1: c[0],
                        y1: c[1],
                        x2: c[2],
                        y2: c[3],
                    })
                } else if let Some(args) = function_args(token, "steps") {
                    parse_steps(args)
                } else {
                    Err("expected linear, ease, ease-in, ease-out, ease-in-out, step-start, step-end, cubic-bezier(...) or steps(...)".to_owned())
                }
            }
        }
    }

    /// Evaluates the curve at `progress`, clamping input and output to `0..=1`.
    #[must_use]
    pub fn apply(self, progress: f32) -> f32 {
        let t = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let value = match self {
            Self::Linear => t,
            Self::Ease => cubic_bezier(t, 0.25, 0.1, 0.25, 1.0),
            Self::EaseIn => cubic_bezier(t, 0.42, 0.0, 1.0, 1.0),
            Self::EaseOut => cubic_bezier(t, 0.0, 0.0, 0.58, 1.0),
            Self::EaseInOut => cubic_bezier(t, 0.42, 0.0, 0.58, 1.0),
            Self::StepStart => steps_eval(t, 1, StepPosition::JumpStart),
            Self::StepEnd => steps_eval(t, 1, StepPosition::JumpEnd),
            Self::CubicBezier { x1, y1, x2, y2 } => cubic_bezier(t, x1, y1, x2, y2),
            Self::Steps { count, position } => steps_eval(t, count, position),
        };
        if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

fn function_args<'a>(token: &'a str, name: &str) -> Option<&'a str> {
    let rest = token.strip_prefix(name)?;
    let rest = rest.strip_prefix('(')?;
    rest.strip_suffix(')')
}

fn parse_cubic_bezier(args: &str) -> Result<[f32; 4], String> {
    let parts: Vec<&str> = args.split(',').collect();
    if parts.len() != 4 {
        return Err("cubic-bezier expects 4 numbers".to_owned());
    }
    let mut out = [0.0_f32; 4];
    for (index, part) in parts.iter().enumerate() {
        let value = part
            .trim()
            .parse::<f32>()
            .map_err(|_| format!("invalid number '{}'", part.trim()))?;
        if !value.is_finite() {
            return Err("cubic-bezier values must be finite".to_owned());
        }
        out[index] = value;
    }
    if !(0.0..=1.0).contains(&out[0]) || !(0.0..=1.0).contains(&out[2]) {
        return Err("cubic-bezier x1 and x2 must be in 0..=1".to_owned());
    }
    Ok(out)
}

fn parse_steps(args: &str) -> Result<Curve, String> {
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

fn steps_eval(t: f32, count: u32, position: StepPosition) -> f32 {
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

fn cubic_bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    let mut u = t;
    for _ in 0..32 {
        let x = bezier_component(u, x1, x2);
        if (x - t).abs() < 1.0e-6 {
            break;
        }
        if x < t {
            low = u;
        } else {
            high = u;
        }
        u = (low + high) * 0.5;
    }
    bezier_component(u, y1, y2)
}

fn bezier_component(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    let a = 3.0 * inv * inv * u * p1;
    let b = 3.0 * inv * u * u * p2;
    a + b + u * u * u
}
