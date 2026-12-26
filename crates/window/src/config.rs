// SPDX-License-Identifier: GPL-3.0-or-later

mod font;
mod theme;
pub(crate) use font::FontConfig;

use serde::Deserialize;
use std::{env, error::Error, fs, io, path::PathBuf};

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Config {
    pub(crate) window: WindowConfig,
    pub(crate) font: FontConfig,
    pub(crate) theme: theme::ThemeConfig,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct WindowConfig {
    pub(crate) title: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: String::from("Corvnox Terminal"),
            width: 960,
            height: 600,
        }
    }
}

impl Config {
    pub(crate) fn load() -> Result<Self, Box<dyn Error>> {
        let Some(path) = config_path() else {
            return Ok(Self::default());
        };

        match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {error}", path.display()),
                )
                .into()
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        let config: Self = toml::from_str(text)?;

        if config.window.title.trim().is_empty()
            || config.window.title.chars().any(char::is_control)
        {
            return Err("Invalid window title".into());
        }

        if !(480..=4096).contains(&config.window.width)
            || !(300..=2160).contains(&config.window.height)
        {
            return Err("Window dimensions out of range".into());
        }

        config.font.validate()?;
        Ok(config)
    }
}

fn config_path() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|home| home.join(".config"))
        })?;

    Some(base.join("corvnox").join("corvnox.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_configuration() {
        let config = Config::parse("").unwrap();
        assert_eq!(config.window.width, 960);
        assert_eq!(config.window.height, 600);
    }

    #[test]
    fn custom_configuration() {
        let config = Config::parse("[window]\ntitle = \"Corvnox Custom\"\nwidth = 1200").unwrap();

        assert_eq!(config.window.title, "Corvnox Custom");
        assert_eq!(config.window.width, 1200);
        assert_eq!(config.window.height, 600);
    }

    #[test]
    fn rejects_invalid_dimensions() {
        assert!(Config::parse("[window]\nwidth = 0").is_err());
    }

    #[test]
    fn rejects_unknown_settings() {
        assert!(Config::parse("[window]\nunknown = true").is_err());
    }

    #[test]
    fn rejects_empty_title() {
        assert!(Config::parse("[window]\ntitle = \"\"").is_err());
    }
}
