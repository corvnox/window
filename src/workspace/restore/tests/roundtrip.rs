// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use crate::config::RestoreConfig;
use crate::workspace::layout::{PaneShape, SplitAxis};

use crate::workspace::restore::{
    PaneSnapshot, RestoreState, TabSnapshot, load_state, sanitize_state, save_state,
};

fn temp_dir(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let path = std::env::temp_dir().join(format!(
        "corvnox-restore-{name}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).unwrap();
    path
}

pub(super) fn sample() -> RestoreState {
    RestoreState {
        version: 1,
        active_tab: 0,
        tabs: vec![TabSnapshot {
            title: "Build".into(),
            manual_title: None,
            pinned: true,
            layout: Some(PaneShape::Split {
                axis: SplitAxis::Horizontal,
                ratio: 0.5,
                first: Box::new(PaneShape::Leaf(0)),
                second: Box::new(PaneShape::Leaf(1)),
            }),
            panes: vec![
                PaneSnapshot {
                    cwd: Some("/work".into()),
                },
                PaneSnapshot::default(),
            ],
        }],
    }
}

#[test]
fn save_load_roundtrip_and_permissions() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("window.state");
    let config = RestoreConfig::default();
    let state = sample();
    save_state(&path, &state, &config).expect("save");
    let loaded = load_state(&path, &config).expect("load");
    assert_eq!(loaded, state);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn corrupt_and_unsafe_state_is_handled() {
    let dir = temp_dir("corrupt");
    let path = dir.join("window.state");
    let config = RestoreConfig::default();
    std::fs::write(&path, "not toml =").unwrap();
    assert!(load_state(&path, &config).is_none());

    let mut state = sample();
    state.tabs[0].title = " bad\u{1b}[31m\u{200b} ".into();
    state.tabs[0].layout = Some(PaneShape::Leaf(9));
    let clean = sanitize_state(state, &config).expect("sanitized");
    assert_eq!(clean.tabs[0].title, "bad[31m");
    assert_eq!(clean.tabs[0].panes.len(), 1);
    assert_eq!(clean.tabs[0].layout, Some(PaneShape::Leaf(0)));

    let mut wrong = sample();
    wrong.version = 99;
    assert!(sanitize_state(wrong, &config).is_none());

    let secret = "version = 1\nclipboard = \"secret\"\n";
    std::fs::write(&path, secret).unwrap();
    assert!(load_state(&path, &config).is_none());
    let _ = std::fs::remove_dir_all(dir);
}
