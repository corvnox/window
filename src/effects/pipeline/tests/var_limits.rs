// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::error::EffectError;
use crate::effects::pipeline::*;

#[test]
fn enforces_var_limits() {
    let mut scope = String::new();
    for index in 0..=MAX_VARS_PER_SCOPE {
        scope.push_str(&format!("var float V{index} 1.0\n"));
    }
    scope.push_str("startgroup\nshaders a\nendgroup\n");
    assert!(matches!(
        parse_pipeline(&scope),
        Err(EffectError::Limit {
            what: "vars in scope",
            max: MAX_VARS_PER_SCOPE,
            ..
        })
    ));

    let mut total = String::new();
    for index in 0..MAX_VARS_PER_SCOPE {
        total.push_str(&format!("var float V{index} 1.0\n"));
    }
    for group in 0..4 {
        total.push_str("startgroup\nshaders a\n");
        for index in 0..MAX_VARS_PER_SCOPE {
            total.push_str(&format!("var float G{group}_{index} 1.0\n"));
        }
        total.push_str("endgroup\n");
    }
    assert!(matches!(
        parse_pipeline(&total),
        Err(EffectError::Limit {
            what: "vars in pipeline",
            max: MAX_VARS_TOTAL,
            ..
        })
    ));
}
