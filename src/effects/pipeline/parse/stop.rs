// SPDX-License-Identifier: GPL-3.0-or-later

//! `animation_stop` directive parsing.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{Event, MAX_DURATION_MS, StopCondition};

use super::parser::Parser;
use super::tokens::parse_ms;

impl Parser {
    pub(super) fn group_stop(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let token = rest.trim();
        if token.is_empty() || token.split_whitespace().count() != 1 {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "animation_stop expects one of: <ms>, <event> or never".to_owned(),
            });
        }
        let stop = if token == "never" {
            StopCondition::Never
        } else if let Ok(ms) = token.parse::<u32>() {
            StopCondition::AfterMs(parse_ms(ms, line_no, "animation_stop", MAX_DURATION_MS)?)
        } else {
            let event = Event::parse(token).map_err(|message| EffectError::InvalidEvent {
                line: line_no,
                event: token.to_owned(),
                message,
            })?;
            StopCondition::OnEvent(event)
        };
        let group = self.group_mut(line_no, "animation_stop")?;
        if group.stop.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_stop directive".to_owned(),
            });
        }
        group.stop = Some(stop);
        Ok(())
    }
}
