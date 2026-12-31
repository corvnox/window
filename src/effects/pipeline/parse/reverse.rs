// SPDX-License-Identifier: GPL-3.0-or-later

//! `animation_reverse` directive parsing.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{MAX_DURATION_MS, ReverseMode};

use super::parser::Parser;
use super::tokens::parse_ms;

impl Parser {
    pub(super) fn group_reverse(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let token = rest.trim();
        let reverse = match token {
            "yes" => ReverseMode::Yes,
            "no" => ReverseMode::No,
            "" => {
                return Err(EffectError::Syntax {
                    line: line_no,
                    message: "animation_reverse expects yes, no or <ms>".to_owned(),
                });
            }
            other => {
                let ms = other
                    .parse::<u32>()
                    .map_err(|_| EffectError::InvalidValue {
                        line: line_no,
                        field: "animation_reverse",
                        message: format!("expected yes, no or <ms>, got '{other}'"),
                    })?;
                ReverseMode::AfterMs(parse_ms(ms, line_no, "animation_reverse", MAX_DURATION_MS)?)
            }
        };
        let group = self.group_mut(line_no, "animation_reverse")?;
        if group.reverse.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_reverse directive".to_owned(),
            });
        }
        group.reverse = Some(reverse);
        Ok(())
    }
}
