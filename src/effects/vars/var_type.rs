// SPDX-License-Identifier: GPL-3.0-or-later

//! Variable type declarations and parsing.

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
