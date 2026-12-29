// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::effects::prelude::PRELUDE;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "corvnox-effects-test-{}-{tag}-{counter}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn write(&self, relative: &str, contents: &str) -> PathBuf {
        let path = self.path.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(&path, contents).expect("write temp file");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn simple_pipeline(shader: &str) -> String {
    format!("startgroup\nshaders {shader}\nendgroup\n")
}

fn simple_shader(marker: &str) -> String {
    format!(
        "// {marker}\nfn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32> {{\n    return color;\n}}\n"
    )
}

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

#[test]
fn external_pipeline_resolution_precedence() {
    let dir = TempDir::new("precedence");
    dir.write("shared.wgsl", &simple_shader("dir version"));
    dir.write(
        "sub/shared.wgsl",
        &simple_shader("next-to-pipeline version"),
    );
    let pipeline_path = dir.write("sub/demo.pipeline", &simple_pipeline("shared"));
    dir.write("sub/demo2.pipeline", &simple_pipeline("only-dir"));

    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&[pipeline_path.display().to_string()]);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.pipelines.len(), 1);
    assert_eq!(
        loaded.pipelines[0].location,
        PipelineLocation::File(pipeline_path.clone())
    );
    let shader = &loaded.pipelines[0].groups[0].shaders[0];
    assert_eq!(
        shader.source,
        ShaderLocation::NextToPipeline(dir.path.join("sub/shared.wgsl"))
    );
    assert!(shader.wgsl.contains("next-to-pipeline version"));
    assert!(!shader.wgsl.contains("dir version"));

    dir.write("only-dir.wgsl", &simple_shader("shader dir version"));
    let pipeline2 = dir.path.join("sub/demo2.pipeline");
    let loaded = loader.load(&[pipeline2.display().to_string()]);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    let shader = &loaded.pipelines[0].groups[0].shaders[0];
    assert_eq!(
        shader.source,
        ShaderLocation::ShaderDir(dir.path.join("only-dir.wgsl"))
    );
    assert!(shader.wgsl.contains("shader dir version"));
}

#[test]
fn relative_pipeline_loads_from_shader_dir() {
    let dir = TempDir::new("relative");
    dir.write("demo.pipeline", &simple_pipeline("custom"));
    dir.write("custom.wgsl", &simple_shader("custom shader"));
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&["demo".to_owned()]);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.pipelines.len(), 1);
    assert_eq!(loaded.pipelines[0].name, "demo");
    assert_eq!(
        loaded.pipelines[0].location,
        PipelineLocation::File(dir.path.join("demo.pipeline"))
    );
    assert!(
        loaded.pipelines[0].groups[0].shaders[0]
            .wgsl
            .contains("custom shader")
    );
}

#[test]
fn folder_bundle_loads_and_wins_over_flat_pipeline() {
    let dir = TempDir::new("bundle");
    dir.write("demo.pipeline", &simple_pipeline("flat"));
    dir.write("flat.wgsl", &simple_shader("flat version"));
    let pipeline = dir.write("demo/demo.pipeline", &simple_pipeline("effect"));
    dir.write("demo/effect.wgsl", &simple_shader("bundle version"));
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&["demo".to_owned()]);
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    assert_eq!(loaded.pipelines.len(), 1);
    assert_eq!(loaded.pipelines[0].name, "demo");
    assert_eq!(
        loaded.pipelines[0].location,
        PipelineLocation::File(pipeline.clone())
    );
    let shader = &loaded.pipelines[0].groups[0].shaders[0];
    assert_eq!(
        shader.source,
        ShaderLocation::NextToPipeline(dir.path.join("demo/effect.wgsl"))
    );
    assert!(shader.wgsl.contains("bundle version"));
    assert!(!shader.wgsl.contains("flat version"));
}

#[test]
fn folder_bundle_without_pipeline_reports_a_warning() {
    let dir = TempDir::new("bundle-missing");
    std::fs::create_dir_all(dir.path.join("demo")).expect("create bundle dir");
    dir.write("demo.pipeline", &simple_pipeline("flat"));
    dir.write("flat.wgsl", &simple_shader("flat version"));
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&["demo".to_owned()]);
    assert!(loaded.pipelines.is_empty());
    let joined = loaded.warnings.join("\n");
    assert!(joined.contains("bundle"), "{joined}");
    assert!(joined.contains("demo.pipeline"), "{joined}");
}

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
fn collects_warnings_without_failing_host() {
    let dir = TempDir::new("warnings");
    dir.write(
        "badvar.pipeline",
        "var float X NaN\nstartgroup\nshaders a\nendgroup\n",
    );
    dir.write("noshader.pipeline", &simple_pipeline("ghost"));
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&[
        "missing".to_owned(),
        "../escape".to_owned(),
        "badvar".to_owned(),
        "noshader".to_owned(),
    ]);
    assert!(loaded.pipelines.is_empty());
    assert!(loaded.warnings.len() >= 4, "{:?}", loaded.warnings);
    let joined = loaded.warnings.join("\n");
    assert!(joined.contains("missing"));
    assert!(joined.contains("escape"));
    assert!(joined.contains("badvar"));
    assert!(joined.contains("ghost"));
}

#[test]
fn rejects_oversize_non_regular_non_utf8_and_symlinks() {
    let dir = TempDir::new("badfiles");
    let oversize = format!(
        "{}{}",
        "#".repeat(MAX_SHADER_FILE_BYTES + 10),
        simple_pipeline("a")
    );
    dir.write("too-big.pipeline", &oversize);
    dir.write("non-utf8.pipeline", "");
    std::fs::write(dir.path.join("non-utf8.pipeline"), [0xff_u8, 0xfe, 0xfd])
        .expect("write non-utf8");
    std::fs::create_dir_all(dir.path.join("is-dir.pipeline")).expect("dir as pipeline");

    let mut names = vec![
        "too-big".to_owned(),
        "non-utf8".to_owned(),
        "is-dir".to_owned(),
    ];
    #[cfg(unix)]
    {
        let target = dir.write("real.pipeline", &simple_pipeline("x-lightning"));
        let link = dir.path.join("link.pipeline");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        names.push("link".to_owned());
    }
    let loader = EffectsLoader::new(Some(dir.path.clone()), true);
    let loaded = loader.load(&names);
    assert!(loaded.pipelines.is_empty());
    let joined = loaded.warnings.join("\n");
    assert!(joined.contains("maximum is 262144"), "{joined}");
    assert!(joined.contains("not valid UTF-8"), "{joined}");
    assert!(joined.contains("not a regular file"), "{joined}");
    #[cfg(unix)]
    assert!(joined.contains("link"), "{joined}");
}

#[test]
fn bounds_pipeline_count_and_duplicates() {
    let names: Vec<String> = (0..65).map(|index| format!("missing{index}")).collect();
    let loader = EffectsLoader::new(None, false);
    let loaded = loader.load(&names);
    assert!(loaded.pipelines.is_empty());
    assert_eq!(loaded.warnings.len(), 65);
    assert!(loaded.warnings[0].contains("65 pipelines requested"));
    assert!(loaded.warnings[0].contains("64"));

    let loaded = loader.load(&["x-trail".to_owned(), "x-trail".to_owned()]);
    assert_eq!(loaded.pipelines.len(), 1);
    assert_eq!(loaded.warnings.len(), 1);
    assert!(loaded.warnings[0].contains("duplicate"));
}

#[test]
fn allow_user_shaders_false_ignores_directory_and_absolute_paths() {
    let dir = TempDir::new("no-user");
    let pipeline = dir.write("demo.pipeline", &simple_pipeline("x-lightning"));
    let loader = EffectsLoader::new(Some(dir.path.clone()), false);
    let loaded = loader.load(&["demo".to_owned()]);
    assert!(loaded.is_empty());
    assert!(loaded.warnings[0].contains("user shaders disabled"));

    let loaded = loader.load(&[pipeline.display().to_string()]);
    assert!(loaded.is_empty());
    assert!(loaded.warnings[0].contains("allow_user_shaders"));
    assert!(loader.shader_dir().is_none());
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
