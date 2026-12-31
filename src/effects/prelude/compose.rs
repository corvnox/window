// SPDX-License-Identifier: GPL-3.0-or-later

//! Shader composition helper.

use super::wgsl::PRELUDE;

/// Prepends [`PRELUDE`] to a user WGSL shader body.
#[must_use]
pub fn compose_shader(user_wgsl: &str) -> String {
    let mut out = String::with_capacity(PRELUDE.len() + user_wgsl.len() + 2);
    out.push_str(PRELUDE);
    if !PRELUDE.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(user_wgsl);
    if !user_wgsl.ends_with('\n') {
        out.push('\n');
    }
    out
}
