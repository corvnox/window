// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;
use crate::config::reload::ReloadResult;

#[test]
fn unchanged_result_accessors_and_into_config() {
    let unchanged = ReloadResult::Unchanged;
    assert!(unchanged.is_unchanged());
    assert!(unchanged.config().is_none());
    assert!(unchanged.error().is_none());
    assert!(unchanged.into_config().is_none());

    let reloaded = ReloadResult::Reloaded(WindowConfig::default());
    assert!(!reloaded.is_unchanged());
    assert_eq!(
        reloaded.config().map(|config| config.title.as_str()),
        Some("Corvnox Terminal")
    );
    assert!(reloaded.error().is_none());
    assert!(reloaded.into_config().is_some());
}
