// SPDX-License-Identifier: GPL-3.0-or-later

//! `var` directive parsing.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{MAX_VARS_PER_SCOPE, MAX_VARS_TOTAL};
use crate::effects::vars::{VarType, parse_var_value};

use super::names::validate_var_name;
use super::parser::Parser;
use super::tokens::split_head;

impl Parser {
    pub(super) fn add_var(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let (type_token, after_type) = split_head(rest);
        if type_token.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "var expects: var <type> <name> <value>".to_owned(),
            });
        }
        let var_type = VarType::parse(type_token).ok_or_else(|| EffectError::InvalidValue {
            line: line_no,
            field: "var type",
            message: format!(
                "expected float, int, uint, bool, float2, float3, float4, vec2, vec3 or vec4, got '{type_token}'"
            ),
        })?;
        let (name, value) = split_head(after_type);
        if name.is_empty() || value.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "var expects: var <type> <name> <value>".to_owned(),
            });
        }
        validate_var_name(name, line_no)?;
        let parsed =
            parse_var_value(var_type, value).map_err(|message| EffectError::InvalidValue {
                line: line_no,
                field: "var value",
                message: format!("'{name}': {message}"),
            })?;
        let scope_len = match &self.group {
            Some(group) => group.vars.len(),
            None => self.vars.len(),
        };
        if scope_len >= MAX_VARS_PER_SCOPE {
            return Err(EffectError::Limit {
                line: line_no,
                what: "vars in scope",
                value: scope_len + 1,
                max: MAX_VARS_PER_SCOPE,
            });
        }
        if self.total_vars >= MAX_VARS_TOTAL {
            return Err(EffectError::Limit {
                line: line_no,
                what: "vars in pipeline",
                value: self.total_vars + 1,
                max: MAX_VARS_TOTAL,
            });
        }
        let target = if let Some(group) = &mut self.group {
            &mut group.vars
        } else {
            &mut self.vars
        };
        if target.get(name).is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: format!("var '{name}'"),
            });
        }
        target.insert(name.to_owned(), parsed);
        self.total_vars += 1;
        Ok(())
    }
}
