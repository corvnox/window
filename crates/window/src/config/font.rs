// SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;
use std::{error::Error, path::PathBuf};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct FontConfig {
    pub(crate) path: Option<PathBuf>,
    pub(crate) fallback_paths: Vec<PathBuf>,
    pub(crate) size: u32,
    pub(crate) padding: u32,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            path: None,
            fallback_paths: Vec::new(),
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
        if self.fallback_paths.len() > 4 {
            return Err("Too many fallback fonts".into());
        }
        if self.path.is_none() && !self.fallback_paths.is_empty() {
            return Err("Fallback fonts require a primary font".into());
        }
        if self.fallback_paths.iter().any(|p| !p.is_absolute()) {
            return Err("Fallback font paths must be absolute".into());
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

#[cfg(test)]
mod fallback_tests {
    use super::*;

    #[test]
    fn parses_fallback_paths() {
        let config: FontConfig =
            toml::from_str("path = '/main.ttf'\nfallback_paths = ['/fallback.ttf']").unwrap();

        assert_eq!(config.fallback_paths.len(), 1);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn rejects_relative_fallback() {
        let config = FontConfig {
            path: Some(PathBuf::from("/main.ttf")),
            fallback_paths: vec![PathBuf::from("fallback.ttf")],
            ..FontConfig::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_fallback_without_primary() {
        let config = FontConfig {
            fallback_paths: vec![PathBuf::from("/fallback.ttf")],
            ..FontConfig::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_too_many_fallbacks() {
        let config = FontConfig {
            path: Some(PathBuf::from("/main.ttf")),
            fallback_paths: vec![PathBuf::from("/fallback.ttf"); 5],
            ..FontConfig::default()
        };
        assert!(config.validate().is_err());
    }
}
