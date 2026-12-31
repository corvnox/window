// SPDX-License-Identifier: GPL-3.0-or-later

//! `attach` and `output_texture` group directives.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::OutputTexture;

use super::parser::Parser;
use super::tokens::parse_single_token;

impl Parser {
    pub(super) fn group_attach(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        if !rest.is_empty() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "attach".to_owned(),
                message: "attach takes no arguments".to_owned(),
            });
        }
        let group = self.group_mut(line_no, "attach")?;
        if group.attach_seen {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "attach directive".to_owned(),
            });
        }
        group.attach_seen = true;
        group.attach_line = Some(line_no);
        Ok(())
    }

    pub(super) fn group_output_texture(
        &mut self,
        rest: &str,
        line_no: usize,
    ) -> Result<(), EffectError> {
        let token = parse_single_token(rest, line_no, "output_texture")?;
        let texture =
            token
                .parse::<OutputTexture>()
                .map_err(|message| EffectError::InvalidValue {
                    line: line_no,
                    field: "output_texture",
                    message,
                })?;
        let group = self.group_mut(line_no, "output_texture")?;
        if group.output_texture.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "output_texture directive".to_owned(),
            });
        }
        group.output_texture = Some(texture);
        Ok(())
    }
}
