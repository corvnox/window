// SPDX-License-Identifier: GPL-3.0-or-later

//! Strict bounded standard base64 decoding.

use super::error::Osc52Error;

/// Strict standard base64 decoder with a decoded-byte cap.
///
/// Accepts padded or unpadded standard base64 (`A-Z`, `a-z`, `0-9`, `+`, `/`).
/// Whitespace and URL-safe characters are rejected.
pub fn decode_base64(input: &[u8], max_decoded: usize) -> Result<Vec<u8>, Osc52Error> {
    let max_encoded = max_decoded
        .saturating_add(2)
        .checked_div(3)
        .unwrap_or(0)
        .saturating_mul(4);
    if input.len() > max_encoded {
        return Err(Osc52Error::TooLarge {
            len: input.len(),
            limit: max_encoded,
        });
    }
    let padding = input.iter().rev().take_while(|byte| **byte == b'=').count();
    if padding > 2 || (padding > 0 && !input.len().is_multiple_of(4)) {
        return Err(Osc52Error::InvalidBase64);
    }
    let Some(data) = input.get(..input.len().saturating_sub(padding)) else {
        return Err(Osc52Error::InvalidBase64);
    };
    if data.len() % 4 == 1 || data.contains(&b'=') {
        return Err(Osc52Error::InvalidBase64);
    }
    let estimate = (data.len() / 4)
        .saturating_mul(3)
        .saturating_add(match data.len() % 4 {
            2 => 1,
            3 => 2,
            _ => 0,
        })
        .min(max_decoded);
    let mut output = Vec::with_capacity(estimate);
    let mut accumulator: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in data {
        let value = base64_value(byte).ok_or(Osc52Error::InvalidBase64)?;
        accumulator = (accumulator << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if output.len() >= max_decoded {
                return Err(Osc52Error::TooLarge {
                    len: output.len().saturating_add(1),
                    limit: max_decoded,
                });
            }
            output.push(((accumulator >> bits) & 0xff) as u8);
            let mask = (1_u32 << bits).wrapping_sub(1);
            accumulator &= mask;
        }
    }
    Ok(output)
}

fn base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}
