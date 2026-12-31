// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline entry point.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{MAX_LINE_BYTES, MAX_PIPELINE_BYTES, Pipeline};

use super::parser::Parser;

/// Parses a `.pipeline` document.
pub fn parse_pipeline(text: &str) -> Result<Pipeline, EffectError> {
    if text.len() > MAX_PIPELINE_BYTES {
        return Err(EffectError::TooLarge {
            bytes: text.len(),
            max: MAX_PIPELINE_BYTES,
        });
    }
    let mut parser = Parser::default();
    for (index, raw_line) in text.lines().enumerate() {
        let line_no = index + 1;
        if raw_line.len() > MAX_LINE_BYTES {
            return Err(EffectError::LineTooLong {
                line: line_no,
                bytes: raw_line.len(),
                max: MAX_LINE_BYTES,
            });
        }
        let without_comment = match raw_line.find('#') {
            Some(pos) => &raw_line[..pos],
            None => raw_line,
        };
        let line = without_comment.trim();
        if line.is_empty() {
            continue;
        }
        parser.parse_line(line, line_no)?;
    }
    parser.finish()
}
