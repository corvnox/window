// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin preview file generation test.

use super::preview_setup::{preview_ppm, render_skin_preview};

#[test]
fn skin_previews_render_to_ppm_for_inspection() {
    let (registry, _warnings) = crate::config::load_default_registry();
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("skin-previews");
    std::fs::create_dir_all(&dir).expect("create preview directory");
    for definition in registry.list() {
        let canvas = render_skin_preview(&registry, &definition.name, None);
        let path = dir.join(format!("{}.ppm", definition.name));
        std::fs::write(&path, preview_ppm(&canvas)).expect("write preview ppm");
        eprintln!("skin preview: {}", path.display());
        assert!(canvas.width() > 0 && canvas.height() > 0);
    }
    let dot = render_skin_preview(&registry, "kitty", Some("dot"));
    let dot_path = dir.join("kitty-dot.ppm");
    std::fs::write(&dot_path, preview_ppm(&dot)).expect("write dot preview ppm");
    eprintln!("skin preview: {}", dot_path.display());
}
