// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::EffectsConfig;
use crate::effects::loader::*;
use crate::effects::prelude::PRELUDE;

use super::fixtures::TempDir;

#[test]
fn disabled_or_empty_config_touches_nothing() {
    let dir = TempDir::new("disabled");
    let mut config = EffectsConfig {
        enabled: false,
        shaders: vec!["x-trail".to_owned()],
        shader_dir: Some(dir.path.join("does-not-exist")),
        allow_user_shaders: true,
        animation_step_ms: 8,
    };
    let loaded = load_effects(&config);
    assert!(loaded.is_empty());
    assert!(loaded.warnings.is_empty());

    config.enabled = true;
    config.shaders.clear();
    let loaded = load_effects(&config);
    assert!(loaded.is_empty());
    assert!(loaded.warnings.is_empty());
    assert!(load_effects(&EffectsConfig::default()).is_empty());
}

#[test]
fn builtin_x_trail_loads_without_user_directory() {
    let config = EffectsConfig {
        enabled: true,
        shaders: vec!["x-trail".to_owned()],
        shader_dir: None,
        allow_user_shaders: false,
        animation_step_ms: 8,
    };
    let loaded = load_effects(&config);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.pipelines.len(), 1);
    assert_eq!(loaded.shader_count(), 1);
    let pipeline = &loaded.pipelines[0];
    assert_eq!(pipeline.name, "x-trail");
    assert_eq!(pipeline.location, PipelineLocation::Builtin);
    assert_eq!(pipeline.pipeline.groups.len(), 1);
    assert_eq!(pipeline.pipeline.groups[0].shaders, vec!["x-lightning"]);
    assert_eq!(pipeline.groups.len(), 1);
    let shader = &pipeline.groups[0].shaders[0];
    assert_eq!(shader.name, "x-lightning");
    assert_eq!(shader.source, ShaderLocation::Builtin);
    assert!(shader.wgsl.starts_with(PRELUDE));
    assert!(shader.wgsl.contains("fn effect_main("));
    assert!(shader.wgsl.contains("const BOLT_INTENSITY: f32 = 0.75;"));
    assert!(shader.wgsl.contains("const BOLT_SEGMENTS: i32 = 12;"));
    assert!(shader.wgsl.contains("const FORK_COUNT: i32 = 4;"));
    assert!(
        shader
            .wgsl
            .contains("const BOLT_CORE_COLOR: vec3<f32> = vec3<f32>(0.75, 0.92, 1.0);")
    );
    assert!(shader.wgsl.contains("fx.cursor_trail_change_time"));
    assert!(shader.wgsl.contains("fx.cursor_trail_prev_edge"));
    assert!(shader.wgsl.contains("fx.cursor_trail_edge"));
}
