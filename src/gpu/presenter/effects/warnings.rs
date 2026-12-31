// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded effects diagnostic warning output.

/// Maximum warnings logged for one effects rebuild.
const MAX_LOGGED_WARNINGS: usize = 32;

pub(super) fn log_warnings(warnings: &[String]) {
    for warning in warnings.iter().take(MAX_LOGGED_WARNINGS) {
        let line = warning.strip_prefix("effects: ").unwrap_or(warning);
        eprintln!("window: effects: {line}");
    }
    if warnings.len() > MAX_LOGGED_WARNINGS {
        eprintln!(
            "window: effects: {} additional warnings suppressed",
            warnings.len() - MAX_LOGGED_WARNINGS
        );
    }
}
