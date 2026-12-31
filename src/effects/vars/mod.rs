// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline variables (`var <type> <name> <value>`) and WGSL `const` substitution.

mod format;
mod map;
mod parse;
mod substitute_line;
mod substitution;
mod value;
mod var_type;

pub use format::format_wgsl_f32;
pub use map::VarMap;
pub use parse::parse_var_value;
pub use substitution::{SubstitutionResult, substitute_vars};
pub use value::VarValue;
pub use var_type::VarType;

#[cfg(test)]
mod tests;
