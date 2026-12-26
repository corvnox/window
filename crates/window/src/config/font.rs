// SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;
use std::{error::Error, path::PathBuf};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct FontConfig {
    pub(crate) path: Option<PathBuf>,
    pub(crate) size: u32,
    pub(crate) padding: u32,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            path: None,
            size: 16,
            padding: 0,
        }
    }
}

impl FontConfig {
    pub(crate) fn validate(&self) -> Result<(), Box<dyn Error>> {
        if !(10..=48).contains(&self.size) {
            return Err("Invalid font size".into());
        }
        if self.padding > 48 {
            return Err("Invalid font padding".into());
        }
        if self.path.as_ref().is_some_and(|p| !p.is_absolute()) {
            return Err("Font path must be absolute".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_font_is_valid() {
        assert!(FontConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_invalid_size() {
        let config = FontConfig {
            size: 0,
            ..FontConfig::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_relative_path() {
        let config = FontConfig {
            path: Some(PathBuf::from("font.ttf")),
            ..FontConfig::default()
        };
        assert!(config.validate().is_err());
    }
}
