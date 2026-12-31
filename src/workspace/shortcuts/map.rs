// SPDX-License-Identifier: GPL-3.0-or-later

//! Configured shortcut override map resolved before built-in shortcuts.

use winit::keyboard::{Key, ModifiersState};

use crate::config::ShortcutsConfig;
use crate::input::Action;

use super::chord::{Chord, parse_chord};

/// Bounded list of configured chord-to-action bindings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShortcutMap {
    enabled: bool,
    bindings: Vec<(Chord, Action)>,
}

impl ShortcutMap {
    /// Builds the map from configuration, skipping invalid/unknown bindings
    /// (config validation rejects them at load time).
    #[must_use]
    pub fn from_config(config: &ShortcutsConfig) -> Self {
        let mut map = Self {
            enabled: config.enabled,
            bindings: Vec::new(),
        };
        if !config.enabled {
            return map;
        }
        for binding in &config.bindings {
            let Some(action) = Action::from_name(&binding.action) else {
                continue;
            };
            let Ok(chord) = parse_chord(&binding.keys) else {
                continue;
            };
            if let Some(existing) = map.bindings.iter_mut().find(|(key, _)| *key == chord) {
                existing.1 = action;
            } else {
                map.bindings.push((chord, action));
            }
        }
        map
    }

    /// Number of active bindings.
    #[must_use]
    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    /// Whether the map has no bindings.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    /// Resolves a key event against configured overrides.
    #[must_use]
    pub fn resolve(&self, key: &Key, mods: ModifiersState) -> Option<Action> {
        if !self.enabled {
            return None;
        }
        self.bindings
            .iter()
            .find(|(chord, _)| chord.matches(key, mods))
            .map(|(_, action)| *action)
    }
}
