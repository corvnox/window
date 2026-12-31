// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level `textures` directive parsing.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::TextureName;

use super::parser::Parser;

impl Parser {
    pub(super) fn top_textures(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        if self.group.is_some() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "textures".to_owned(),
                message: "textures is only allowed at top level".to_owned(),
            });
        }
        if self.textures.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "textures directive".to_owned(),
            });
        }
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.is_empty() {
            return Err(EffectError::InvalidValue {
                line: line_no,
                field: "textures",
                message: "expected at least one of a, b, persist".to_owned(),
            });
        }
        if tokens.len() > 3 {
            return Err(EffectError::Limit {
                line: line_no,
                what: "textures",
                value: tokens.len(),
                max: 3,
            });
        }
        let mut textures = Vec::with_capacity(tokens.len());
        for token in tokens {
            let texture = TextureName::parse(token).ok_or_else(|| EffectError::InvalidValue {
                line: line_no,
                field: "textures",
                message: format!("expected a, b or persist, got '{token}'"),
            })?;
            if textures.contains(&texture) {
                return Err(EffectError::InvalidValue {
                    line: line_no,
                    field: "textures",
                    message: format!("duplicate texture '{token}'"),
                });
            }
            textures.push(texture);
        }
        self.textures = Some(textures);
        Ok(())
    }
}
