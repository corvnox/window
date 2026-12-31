// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::loader::*;

use super::fixtures::{TempDir, simple_pipeline, simple_shader};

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
