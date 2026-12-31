// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::loader::*;

use super::fixtures::{TempDir, simple_pipeline};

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
