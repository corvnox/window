// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::ShellIntegrationConfig;

use super::*;

#[test]
fn installs_embedded_shell_assets_into_temp_dir() {
    let dir = std::env::temp_dir().join(format!(
        "corvnox-shell-install-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    let config = ShellIntegrationConfig {
        enabled: true,
        install_shell: true,
        install_terminfo: false,
        shell_dir: Some(dir.to_string_lossy().into_owned()),
        terminfo_dir: None,
    };
    let summary = install_shell_integration(&config).expect("install shell");
    assert_eq!(summary.shell_files, 6);
    assert_eq!(summary.shell_dir.as_deref(), Some(dir.as_path()));
    assert!(dir.join("bash.sh").is_file());
    assert!(dir.join("zsh.zsh").is_file());
    assert!(summary.status_line().contains("6 shell files"));

    let again = install_shell_integration(&config).expect("idempotent");
    assert_eq!(again.shell_files, 6);

    let disabled = ShellIntegrationConfig {
        enabled: false,
        ..config.clone()
    };
    assert!(install_shell_integration(&disabled).is_err());
    let nothing = ShellIntegrationConfig {
        install_shell: false,
        ..config
    };
    assert!(install_shell_integration(&nothing).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
