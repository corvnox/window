// SPDX-License-Identifier: GPL-3.0-or-later

//! Event list parsing for animation start and toggle directives.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{Event, MAX_EVENTS_PER_DIRECTIVE, MAX_USER_EVENT_LEN};

use super::parser::Parser;

pub(super) enum EventSlot {
    Start,
    Toggle,
}

impl Parser {
    pub(super) fn group_events(
        &mut self,
        rest: &str,
        line_no: usize,
        directive: &str,
        slot: EventSlot,
    ) -> Result<(), EffectError> {
        let events = parse_events(rest, line_no)?;
        let group = self.group_mut(line_no, directive)?;
        let target = match slot {
            EventSlot::Start => &mut group.start_events,
            EventSlot::Toggle => &mut group.toggle_events,
        };
        if target.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: format!("{directive} directive"),
            });
        }
        *target = Some(events);
        Ok(())
    }
}

fn parse_events(rest: &str, line_no: usize) -> Result<Vec<Event>, EffectError> {
    let trimmed = rest.trim();
    if trimmed.is_empty() {
        return Err(EffectError::Syntax {
            line: line_no,
            message: "expected one or more events separated by '|'".to_owned(),
        });
    }
    let tokens: Vec<&str> = trimmed.split('|').collect();
    if tokens.len() > MAX_EVENTS_PER_DIRECTIVE {
        return Err(EffectError::Limit {
            line: line_no,
            what: "events per directive",
            value: tokens.len(),
            max: MAX_EVENTS_PER_DIRECTIVE,
        });
    }
    let mut events = Vec::with_capacity(tokens.len());
    for token in tokens {
        let token = token.trim();
        if token.is_empty() {
            return Err(EffectError::InvalidEvent {
                line: line_no,
                event: String::new(),
                message: "empty event in '|' separated list".to_owned(),
            });
        }
        if token.len() > MAX_USER_EVENT_LEN + 5 {
            return Err(EffectError::InvalidEvent {
                line: line_no,
                event: token.chars().take(32).collect(),
                message: "event token is too long".to_owned(),
            });
        }
        let event = Event::parse(token).map_err(|message| EffectError::InvalidEvent {
            line: line_no,
            event: token.to_owned(),
            message,
        })?;
        events.push(event);
    }
    Ok(events)
}
