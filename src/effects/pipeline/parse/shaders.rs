// SPDX-License-Identifier: GPL-3.0-or-later

//! `shaders` directive parsing.

use crate::config::is_valid_shader_name;
use crate::effects::error::EffectError;
use crate::effects::pipeline::types::MAX_SHADERS_PER_GROUP;

use super::parser::Parser;

impl Parser {
    pub(super) fn group_shaders(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let group = self.group_mut(line_no, "shaders")?;
        if group.shaders.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "shaders directive".to_owned(),
            });
        }
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "shaders expects at least one shader name".to_owned(),
            });
        }
        if tokens.len() > MAX_SHADERS_PER_GROUP {
            return Err(EffectError::Limit {
                line: line_no,
                what: "shaders per group",
                value: tokens.len(),
                max: MAX_SHADERS_PER_GROUP,
            });
        }
        let mut shaders = Vec::with_capacity(tokens.len());
        for token in tokens {
            if !is_valid_shader_name(token) {
                return Err(EffectError::InvalidName {
                    line: line_no,
                    name: token.to_owned(),
                    message: "shader names are single tokens of ASCII letters, digits, '.', '_' or '-' (max 64 chars)",
                });
            }
            shaders.push(token.to_owned());
        }
        group.shaders = Some(shaders);
        Ok(())
    }
}
