// SPDX-License-Identifier: GPL-3.0-or-later

//! Variable name validation.

use crate::effects::error::EffectError;

pub(super) fn validate_var_name(name: &str, line_no: usize) -> Result<(), EffectError> {
    let bytes = name.as_bytes();
    let valid_first = bytes
        .first()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_');
    let valid_rest = bytes
        .iter()
        .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
    if !valid_first || !valid_rest || name.len() > 64 {
        return Err(EffectError::InvalidName {
            line: line_no,
            name: name.to_owned(),
            message: "variable names must be WGSL identifiers (ASCII letters, digits, '_', max 64 chars)",
        });
    }
    Ok(())
}
