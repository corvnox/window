// SPDX-License-Identifier: GPL-3.0-or-later

//! Curve token parsing.

use crate::effects::pipeline::types::Curve;

use super::steps::parse_steps;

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
