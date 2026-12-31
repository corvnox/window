// SPDX-License-Identifier: GPL-3.0-or-later

//! Token splitting and numeric argument helpers.

use crate::effects::error::EffectError;

pub(super) fn split_head(line: &str) -> (&str, &str) {
    match line.find(char::is_whitespace) {
        Some(pos) => (&line[..pos], line[pos..].trim()),
        None => (line, ""),
    }
}

pub(super) fn parse_single_token<'a>(
    rest: &'a str,
    line_no: usize,
    field: &'static str,
) -> Result<&'a str, EffectError> {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() != 1 {
        return Err(EffectError::Syntax {
            line: line_no,
            message: format!("{field} expects exactly one argument"),
        });
    }
    Ok(tokens[0])
}

pub(super) fn parse_single_u32(
    rest: &str,
    line_no: usize,
    field: &'static str,
) -> Result<u32, EffectError> {
    let token = parse_single_token(rest, line_no, field)?;
    token.parse::<u32>().map_err(|_| EffectError::InvalidValue {
        line: line_no,
        field,
        message: format!("expected a non-negative integer, got '{token}'"),
    })
}

pub(super) fn parse_ms(
    value: u32,
    line_no: usize,
    field: &'static str,
    max: u32,
) -> Result<u32, EffectError> {
    if value > max {
        return Err(EffectError::InvalidValue {
            line: line_no,
            field,
            message: format!("expected 0..={max} ms, got {value}"),
        });
    }
    Ok(value)
}

pub(super) fn parse_ms_nonzero(
    value: u32,
    line_no: usize,
    field: &'static str,
    max: u32,
) -> Result<u32, EffectError> {
    if value == 0 || value > max {
        return Err(EffectError::InvalidValue {
            line: line_no,
            field,
            message: format!("expected 1..={max} ms, got {value}"),
        });
    }
    Ok(value)
}
