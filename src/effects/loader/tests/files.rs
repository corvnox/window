// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::loader::*;

use super::fixtures::{TempDir, simple_pipeline};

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
