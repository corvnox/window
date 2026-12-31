// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile-aware session spawn with optional cwd and allowlisted env values.

use corvnox_kernel::TerminalColors;
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::SessionHost;

use crate::error::WindowError;

use super::super::session::SessionBridge;

impl SessionBridge {
    /// Spawns a shell/command with optional cwd and environment overrides.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_configured(
        cols: u16,
        rows: u16,
        scrollback_lines: usize,
        colors: TerminalColors,
        program: &str,
        args: &[&str],
        cwd: Option<&str>,
        env: &[(String, String)],
    ) -> Result<Self, WindowError> {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let mut spec = SpawnSpec::new(program)
            .env("TERM", "xterm-256color")
            .env("COLORTERM", "truecolor")
            .size(PtySize::new(rows, cols));
        for arg in args {
            spec = spec.arg(*arg);
        }
        if let Some(cwd) = cwd.filter(|value| !value.is_empty()) {
            spec = spec.cwd(cwd);
        }
        for (key, value) in env {
            spec = spec.env(key.clone(), value.clone());
        }
        let mut config = corvnox_kernel::TerminalConfig::new(usize::from(cols), usize::from(rows));
        config.scrollback_lines = scrollback_lines;
        config.policy.scroll_events = true;
        let host =
            SessionHost::spawn_with_config_and_colors(&UnixBackend::new(), spec, config, colors)
                .map_err(|error| WindowError::Session(error.to_string()))?;
        Ok(Self { host, cols, rows })
    }
}
