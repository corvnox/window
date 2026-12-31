// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed variable values and WGSL literal rendering.

use super::format::format_wgsl_f32;
use super::var_type::VarType;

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
