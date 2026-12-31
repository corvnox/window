// SPDX-License-Identifier: GPL-3.0-or-later

//! WGSL `const` declaration substitution.

use super::map::VarMap;
use super::substitute_line::substitute_line;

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
