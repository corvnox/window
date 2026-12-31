// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;
use crate::config::reload::{ConfigWatcher, ReloadResult};

pub(super) fn expect_reloaded(watcher: &mut ConfigWatcher) -> WindowConfig {
    match watcher.poll() {
        ReloadResult::Reloaded(config) => config,
        other => panic!("expected Reloaded, got {other:?}"),
    }
}
