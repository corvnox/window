// SPDX-License-Identifier: GPL-3.0-or-later

//! Effect scheduler wake deadline combination.

use std::time::{Duration, Instant};

/// Combines the base event-loop wake deadline with the effects scheduler
/// deadline. Returns `(wake, redraw)`; `redraw` is `true` when an effects
/// deadline is due now and a redraw must be requested. Without effects the
/// base deadline is returned unchanged, so idle loops do not spin at the
/// animation step rate.
pub(crate) fn next_effects_wake(
    now: Instant,
    base: Instant,
    deadline: Option<Instant>,
) -> (Instant, bool) {
    let mut wake = base;
    let mut redraw = false;
    if let Some(deadline) = deadline {
        if deadline <= now {
            redraw = true;
            let retry = now + Duration::from_millis(1);
            if retry < wake {
                wake = retry;
            }
        } else if deadline < wake {
            wake = deadline;
        }
    }
    (wake, redraw)
}
