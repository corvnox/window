// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::config::ExportConfig;

#[test]
fn export_sanitizes_caps_and_writes() {
    let text = "ok\u{1b}[31m\u{200b}\u{202e}line\n\ttab";
    assert_eq!(sanitize_export(text, 1024), "ok[31mline\n\ttab");
    let capped = sanitize_export("éééé", 5);
    assert!(capped.len() <= 5);
    assert_eq!(capped, "éé");
    let dir = std::env::temp_dir().join(format!(
        "corvnox-export-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    let path = dir.join("out.txt");
    let config = ExportConfig {
        max_bytes: 16,
        ..ExportConfig::default()
    };
    assert_eq!(write_export(&path, "0123456789abcdefgh", &config), Ok(16));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "0123456789abcdef");
    let disabled = ExportConfig {
        enabled: false,
        ..config
    };
    assert!(write_export(&path, "x", &disabled).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
