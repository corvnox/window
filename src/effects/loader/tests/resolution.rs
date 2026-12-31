// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::loader::*;

use super::fixtures::{TempDir, simple_pipeline, simple_shader};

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
