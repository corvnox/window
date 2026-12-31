// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached-tab external window command planning.

use std::path::Path;

/// Command plan for spawning a new window for a detached tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetachPlan {
    /// Executable path to launch.
    pub program: String,
    /// Arguments passed to the new window process.
    pub args: Vec<String>,
}

impl DetachPlan {
    /// Builds the process command without spawning it.
    #[must_use]
    pub fn command(&self) -> std::process::Command {
        let mut command = std::process::Command::new(&self.program);
        command.args(&self.args);
        command
    }
}

/// Builds the external window launch plan for the current executable.
#[must_use]
pub fn plan_detach(exe: &str, config_path: Option<&Path>) -> Option<DetachPlan> {
    if exe.trim().is_empty() || exe.chars().any(char::is_control) {
        return None;
    }
    let mut args = vec!["--detached-tab".to_owned()];
    if let Some(path) = config_path {
        let text = path.to_str()?;
        if text.is_empty() || text.chars().any(char::is_control) {
            return None;
        }
        args.push("--config".to_owned());
        args.push(text.to_owned());
    }
    Some(DetachPlan {
        program: exe.to_owned(),
        args,
    })
}
