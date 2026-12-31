// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::pipeline::*;
use crate::effects::vars::VarValue;

#[test]
fn effective_vars_override_top_level() {
    let text = r#"
        var float X 1.0
        var int N 2
        startgroup
            shaders a
            var float X 3.0
        endgroup
        startgroup
            shaders b
        endgroup
    "#;
    let pipeline = parse_pipeline(text).expect("vars");
    let first = pipeline.effective_vars(0);
    assert_eq!(first.get("X"), Some(&VarValue::Float(3.0)));
    assert_eq!(first.get("N"), Some(&VarValue::Int(2)));
    let second = pipeline.effective_vars(1);
    assert_eq!(second.get("X"), Some(&VarValue::Float(1.0)));
    assert_eq!(pipeline.shader_names(), vec!["a", "b"]);
}
