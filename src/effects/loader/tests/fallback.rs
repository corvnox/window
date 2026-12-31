// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use crate::effects::loader::*;

use super::fixtures::{TempDir, simple_pipeline};

#[test]
fn builtin_shader_is_used_as_fallback() {
    let dir = TempDir::new("builtin-shader");
    dir.write("usebuiltin.pipeline", &simple_pipeline("x-lightning"));
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&["usebuiltin".to_owned()]);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    let shader = &loaded.pipelines[0].groups[0].shaders[0];
    assert_eq!(shader.source, ShaderLocation::Builtin);
    assert!(shader.wgsl.contains("BOLT_DURATION"));
}

#[test]
fn group_variables_override_top_level_per_group() {
    let dir = TempDir::new("vars");
    let pipeline = r#"
        var float X 1.0
        startgroup
            shaders tweak
            var float X 2.0
        endgroup
        startgroup
            shaders tweak
        endgroup
    "#;
    dir.write("vars.pipeline", pipeline);
    dir.write(
        "tweak.wgsl",
        "const X: f32 = 0.0;\nfn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32> { return color * X; }\n",
    );
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&["vars".to_owned()]);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    let groups = &loaded.pipelines[0].groups;
    assert!(groups[0].shaders[0].wgsl.contains("const X: f32 = 2.0;"));
    assert!(groups[1].shaders[0].wgsl.contains("const X: f32 = 1.0;"));
}

#[test]
fn default_shader_dir_prefers_xdg_or_home() {
    let path = default_shader_dir();
    if std::env::var_os("XDG_CONFIG_HOME").is_some() || std::env::var_os("HOME").is_some() {
        let path = path.expect("default dir");
        assert!(
            path.ends_with(Path::new("corvnox/shaders")),
            "{}",
            path.display()
        );
    }
}
