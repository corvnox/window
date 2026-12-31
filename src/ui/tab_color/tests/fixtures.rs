// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::TabColorRuleConfig;

pub(super) fn rule(title: Option<&str>, cwd: Option<&str>) -> TabColorRuleConfig {
    TabColorRuleConfig {
        match_title: title.map(str::to_owned),
        match_cwd: cwd.map(str::to_owned),
        ..TabColorRuleConfig::default()
    }
}
