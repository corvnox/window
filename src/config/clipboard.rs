// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipboard protocol policy (`[clipboard]`).
//!
//! Both switches default to `false`: untrusted terminal output cannot write to
//! the system clipboard, and OSC 52 read requests receive no reply. Enabling
//! `osc52_write` allows bounded UTF-8 writes for the `c` and `p` selections.
//! Enabling `osc52_read` never exposes clipboard contents: the host only
//! replies with an explicitly empty selection so applications do not wait for
//! a response.

use serde::{Deserialize, Serialize};

/// Clipboard policy for terminal-initiated OSC 52 requests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClipboardConfig {
    /// Allow OSC 52 clipboard writes for selections `c` and `p` (default
    /// `false`).
    pub osc52_write: bool,
    /// Reply with an empty selection to OSC 52 read requests (default `false`;
    /// clipboard contents are never sent).
    pub osc52_read: bool,
}

#[cfg(test)]
mod tests {
    use super::ClipboardConfig;
    use crate::config::WindowConfig;

    #[test]
    fn defaults_deny_osc52_write_and_read() {
        let config = ClipboardConfig::default();
        assert!(!config.osc52_write);
        assert!(!config.osc52_read);
        assert_eq!(
            WindowConfig::parse("").expect("defaults").clipboard,
            ClipboardConfig::default()
        );
    }

    #[test]
    fn parses_and_roundtrips_clipboard_table() {
        let config = WindowConfig::parse("[clipboard]\nosc52_write = true\nosc52_read = true\n")
            .expect("clipboard config");
        assert!(config.clipboard.osc52_write);
        assert!(config.clipboard.osc52_read);
        let serialized = toml::to_string(&config).expect("serialize");
        let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
        assert_eq!(roundtrip.clipboard, config.clipboard);
    }

    #[test]
    fn rejects_unknown_and_non_boolean_clipboard_keys() {
        assert!(WindowConfig::parse("[clipboard]\nunknown = true\n").is_err());
        assert!(WindowConfig::parse("[clipboard]\nosc52_write = \"yes\"\n").is_err());
        assert!(WindowConfig::parse("[clipboard]\nosc52_read = 1\n").is_err());
    }

    #[test]
    fn selecting_one_switch_leaves_the_other_disabled() {
        let config = WindowConfig::parse("[clipboard]\nosc52_write = true\n").expect("write only");
        assert!(config.clipboard.osc52_write);
        assert!(!config.clipboard.osc52_read);
    }
}
