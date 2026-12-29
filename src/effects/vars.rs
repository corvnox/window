// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline variables (`var <type> <name> <value>`) and WGSL `const` substitution.

/// Variable type declared in a `.pipeline`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VarType {
    /// `float` / WGSL `f32`.
    Float,
    /// `int` / WGSL `i32`.
    Int,
    /// `uint` / WGSL `u32`.
    Uint,
    /// `bool`.
    Bool,
    /// `float2` or `vec2` / WGSL `vec2<f32>`.
    Vec2,
    /// `float3` or `vec3` / WGSL `vec3<f32>`.
    Vec3,
    /// `float4` or `vec4` / WGSL `vec4<f32>`.
    Vec4,
}

impl VarType {
    /// Parses the type token of a `var` directive.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "float" | "f32" => Some(Self::Float),
            "int" | "i32" => Some(Self::Int),
            "uint" | "u32" => Some(Self::Uint),
            "bool" => Some(Self::Bool),
            "float2" | "vec2" => Some(Self::Vec2),
            "float3" | "vec3" => Some(Self::Vec3),
            "float4" | "vec4" => Some(Self::Vec4),
            _ => None,
        }
    }

    /// Returns the canonical `.pipeline` type name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Int => "int",
            Self::Uint => "uint",
            Self::Bool => "bool",
            Self::Vec2 => "float2",
            Self::Vec3 => "float3",
            Self::Vec4 => "float4",
        }
    }
}

/// Typed variable value.
#[derive(Clone, Debug, PartialEq)]
pub enum VarValue {
    /// Finite `f32`.
    Float(f32),
    /// Signed 32-bit integer.
    Int(i32),
    /// Unsigned 32-bit integer.
    Uint(u32),
    /// Boolean.
    Bool(bool),
    /// Two finite floats.
    Vec2([f32; 2]),
    /// Three finite floats.
    Vec3([f32; 3]),
    /// Four finite floats.
    Vec4([f32; 4]),
}

impl VarValue {
    /// Returns the value's type.
    #[must_use]
    pub const fn var_type(&self) -> VarType {
        match self {
            Self::Float(_) => VarType::Float,
            Self::Int(_) => VarType::Int,
            Self::Uint(_) => VarType::Uint,
            Self::Bool(_) => VarType::Bool,
            Self::Vec2(_) => VarType::Vec2,
            Self::Vec3(_) => VarType::Vec3,
            Self::Vec4(_) => VarType::Vec4,
        }
    }

    /// Renders the value as a WGSL literal.
    #[must_use]
    pub fn to_wgsl(&self) -> String {
        match self {
            Self::Float(value) => format_wgsl_f32(*value),
            Self::Int(value) => value.to_string(),
            Self::Uint(value) => format!("{value}u"),
            Self::Bool(value) => value.to_string(),
            Self::Vec2([x, y]) => format!(
                "vec2<f32>({}, {})",
                format_wgsl_f32(*x),
                format_wgsl_f32(*y)
            ),
            Self::Vec3([x, y, z]) => format!(
                "vec3<f32>({}, {}, {})",
                format_wgsl_f32(*x),
                format_wgsl_f32(*y),
                format_wgsl_f32(*z)
            ),
            Self::Vec4([x, y, z, w]) => format!(
                "vec4<f32>({}, {}, {}, {})",
                format_wgsl_f32(*x),
                format_wgsl_f32(*y),
                format_wgsl_f32(*z),
                format_wgsl_f32(*w)
            ),
        }
    }
}

/// Formats a finite `f32` for WGSL, keeping a decimal point.
#[must_use]
pub fn format_wgsl_f32(value: f32) -> String {
    let mut rendered = format!("{value}");
    if value.is_finite() && !rendered.contains(['.', 'e', 'E']) {
        rendered.push_str(".0");
    }
    rendered
}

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

/// Ordered map of variable names to typed values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VarMap {
    entries: Vec<(String, VarValue)>,
}

impl VarMap {
    /// Creates an empty map.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Inserts or replaces a variable, returning the previous value.
    pub fn insert(&mut self, name: String, value: VarValue) -> Option<VarValue> {
        if let Some((_, existing)) = self.entries.iter_mut().find(|(key, _)| *key == name) {
            return Some(std::mem::replace(existing, value));
        }
        self.entries.push((name, value));
        None
    }

    /// Looks up a variable by name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&VarValue> {
        self.entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    /// Iterates over entries in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &VarValue)> {
        self.entries
            .iter()
            .map(|(name, value)| (name.as_str(), value))
    }

    /// Number of variables.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the map has no variables.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Result of substituting pipeline variables into WGSL `const` declarations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubstitutionResult {
    /// Rewritten WGSL source.
    pub wgsl: String,
    /// Variable names that replaced a WGSL `const` value.
    pub applied: Vec<String>,
    /// Non-fatal problems (for example type mismatches).
    pub warnings: Vec<String>,
}

/// Replaces typed `const NAME: <type> = <expr>;` values from `vars`.
#[must_use]
pub fn substitute_vars(source: &str, vars: &VarMap) -> SubstitutionResult {
    let mut result = SubstitutionResult {
        wgsl: String::with_capacity(source.len()),
        applied: Vec::new(),
        warnings: Vec::new(),
    };
    let mut line_no = 0_usize;
    for raw_line in source.split_inclusive('\n') {
        line_no += 1;
        let (content, ending) = split_line_ending(raw_line);
        match substitute_line(
            content,
            vars,
            line_no,
            &mut result.applied,
            &mut result.warnings,
        ) {
            Some(rewritten) => result.wgsl.push_str(&rewritten),
            None => result.wgsl.push_str(content),
        }
        result.wgsl.push_str(ending);
    }
    result
}

fn split_line_ending(line: &str) -> (&str, &str) {
    if let Some(content) = line.strip_suffix("\r\n") {
        (content, "\r\n")
    } else if let Some(content) = line.strip_suffix('\n') {
        (content, "\n")
    } else {
        (line, "")
    }
}

fn substitute_line(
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

#[cfg(test)]
mod tests;
