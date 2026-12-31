// SPDX-License-Identifier: GPL-3.0-or-later

//! Poll and wake deadline scheduling for the event loop.

use std::time::{Duration, Instant};

/// Poll interval for the TOML configuration live reload watcher.
pub(super) const RELOAD_INTERVAL: Duration = Duration::from_millis(500);

/// Short pump interval used while PTY/input activity is recent.
const FAST_POLL_INTERVAL: Duration = Duration::from_millis(8);

pub(super) fn next_wake_deadline(now: Instant, next_reload: Instant, active: bool) -> Instant {
    if active {
        let fast = now + FAST_POLL_INTERVAL;
        if fast < next_reload {
            return fast;
        }
    }
    next_reload
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_schedule_is_fast_while_active_and_reload_interval_when_idle() {
        let now = Instant::now();
        let reload = now + Duration::from_millis(500);
        assert_eq!(
            next_wake_deadline(now, reload, true),
            now + FAST_POLL_INTERVAL
        );
        assert_eq!(next_wake_deadline(now, reload, false), reload);
        let soon_reload = now + Duration::from_millis(2);
        assert_eq!(
            next_wake_deadline(now, soon_reload, true),
            soon_reload,
            "an imminent reload deadline is never delayed"
        );
    }
}
