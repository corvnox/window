// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-line WGSL `const` rewriting.

use super::map::VarMap;
use super::var_type::VarType;

pub(super) fn substitute_line(
    line: &str,
    vars: &VarMap,
    line_no: usize,
    applied: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Option<String> {
    let indent = line.len() - line.trim_start().len();
    let trimmed = line.trim_start();
    let after_const = trimmed.strip_prefix("const")?;
    let first = after_const.chars().next()?;
    if !first.is_whitespace() {
        return None;
    }
    let ws_len = after_const.len() - after_const.trim_start().len();
    let rest_start = "const".len() + ws_len;
    let rest = &trimmed[rest_start..];
    let ident_len = rest
        .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .unwrap_or(rest.len());
    let ident = &rest[..ident_len];
    if ident.is_empty() {
        return None;
    }
    let after_ident_start = rest_start + ident_len;
    let after_ident = &trimmed[after_ident_start..];
    let colon_rel = after_ident.find(':')?;
    if !after_ident[..colon_rel].trim().is_empty() {
        return None;
    }
    let after_colon_start = after_ident_start + colon_rel + 1;
    let after_colon = &trimmed[after_colon_start..];
    let eq_rel = after_colon.find('=')?;
    let declared_type = after_colon[..eq_rel].trim();
    if declared_type.is_empty() {
        return None;
    }
    let after_eq_start = after_colon_start + eq_rel + 1;
    let semi_rel = trimmed[after_eq_start..].find(';')?;
    let semi_abs = indent + after_eq_start + semi_rel;
    let eq_abs = indent + after_colon_start + eq_rel;
    let value = vars.get(ident)?;
    if !wgsl_type_matches(value.var_type(), declared_type) {
        warnings.push(format!(
            "WGSL line {line_no}: const '{ident}' has type '{declared_type}' but var is {}; left unchanged",
            value.var_type().as_str()
        ));
        return None;
    }
    let literal = value.to_wgsl();
    applied.push(ident.to_owned());
    Some(format!(
        "{} {};{}",
        &line[..=eq_abs],
        literal,
        &line[semi_abs + 1..]
    ))
}

fn wgsl_type_matches(var_type: VarType, wgsl_type: &str) -> bool {
    let declared = wgsl_type.trim();
    match var_type {
        VarType::Float => declared == "f32",
        VarType::Int => declared == "i32",
        VarType::Uint => declared == "u32",
        VarType::Bool => declared == "bool",
        VarType::Vec2 => matches!(declared, "vec2<f32>" | "vec2f"),
        VarType::Vec3 => matches!(declared, "vec3<f32>" | "vec3f"),
        VarType::Vec4 => matches!(declared, "vec4<f32>" | "vec4f"),
    }
}
