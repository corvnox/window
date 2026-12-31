// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed variable value parsing.

use super::value::VarValue;
use super::var_type::VarType;

/// Parses a value token according to the declared variable type.
pub fn parse_var_value(var_type: VarType, raw: &str) -> Result<VarValue, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err("missing value".to_owned());
    }
    match var_type {
        VarType::Float => {
            let parsed = value
                .parse::<f32>()
                .map_err(|_| format!("expected a float, got '{value}'"))?;
            if !parsed.is_finite() {
                return Err("float must be finite".to_owned());
            }
            Ok(VarValue::Float(parsed))
        }
        VarType::Int => value
            .parse::<i32>()
            .map(VarValue::Int)
            .map_err(|_| format!("expected an int, got '{value}'")),
        VarType::Uint => value
            .parse::<u32>()
            .map(VarValue::Uint)
            .map_err(|_| format!("expected a uint, got '{value}'")),
        VarType::Bool => match value {
            "true" => Ok(VarValue::Bool(true)),
            "false" => Ok(VarValue::Bool(false)),
            _ => Err(format!("expected true or false, got '{value}'")),
        },
        VarType::Vec2 => {
            let values = parse_vec_components(value, 2)?;
            Ok(VarValue::Vec2([values[0], values[1]]))
        }
        VarType::Vec3 => {
            let values = parse_vec_components(value, 3)?;
            Ok(VarValue::Vec3([values[0], values[1], values[2]]))
        }
        VarType::Vec4 => {
            let values = parse_vec_components(value, 4)?;
            Ok(VarValue::Vec4([values[0], values[1], values[2], values[3]]))
        }
    }
}

fn parse_vec_components(value: &str, arity: usize) -> Result<Vec<f32>, String> {
    let (prefix, rest) = value
        .split_once('(')
        .ok_or_else(|| format!("expected float{arity}(...) or vec{arity}(...)"))?;
    let inner = rest
        .strip_suffix(')')
        .ok_or_else(|| "missing closing ')'".to_owned())?;
    let prefix = prefix.trim();
    let accepted = prefix == format!("float{arity}")
        || prefix == format!("vec{arity}")
        || prefix == format!("vec{arity}<f32>");
    if !accepted {
        return Err(format!(
            "expected float{arity}(...) or vec{arity}(...), got '{prefix}'"
        ));
    }
    let parts: Vec<&str> = inner.split(',').collect();
    if parts.len() != arity {
        return Err(format!("{arity} components expected, got {}", parts.len()));
    }
    let mut values = Vec::with_capacity(arity);
    for part in parts {
        let parsed = part
            .trim()
            .parse::<f32>()
            .map_err(|_| format!("invalid component '{}'", part.trim()))?;
        if !parsed.is_finite() {
            return Err("components must be finite".to_owned());
        }
        values.push(parsed);
    }
    Ok(values)
}
