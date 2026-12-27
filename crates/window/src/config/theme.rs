// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_session::TerminalColors;
use corvnox_types::Rgb8;
use serde::{Deserialize, Deserializer, de};

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct ThemeConfig {
    #[serde(deserialize_with = "color")]
    foreground: Option<Rgb8>,
    #[serde(deserialize_with = "color")]
    background: Option<Rgb8>,
    #[serde(deserialize_with = "color")]
    cursor: Option<Rgb8>,
    #[serde(deserialize_with = "palette")]
    palette: [Option<Rgb8>; 16],
}

impl ThemeConfig {
    pub(crate) fn colors(&self) -> TerminalColors {
        TerminalColors {
            foreground: self.foreground,
            background: self.background,
            cursor: self.cursor,
            ansi: self.palette,
        }
    }
}

fn color<'de, D>(deserializer: D) -> Result<Option<Rgb8>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;

    parse_hex(&value)
        .map(Some)
        .ok_or_else(|| de::Error::custom("Expected a #RRGGBB colour"))
}

fn palette<'de, D>(deserializer: D) -> Result<[Option<Rgb8>; 16], D::Error>
where
    D: Deserializer<'de>,
{
    const NAMES: [&str; 16] = [
        "black",
        "red",
        "green",
        "yellow",
        "blue",
        "magenta",
        "cyan",
        "white",
        "bright_black",
        "bright_red",
        "bright_green",
        "bright_yellow",
        "bright_blue",
        "bright_magenta",
        "bright_cyan",
        "bright_white",
    ];

    let entries = std::collections::BTreeMap::<String, String>::deserialize(deserializer)?;
    let mut colors = [None; 16];

    for (name, value) in entries {
        let index = NAMES
            .iter()
            .position(|key| *key == name.as_str())
            .ok_or_else(|| {
                <D::Error as de::Error>::custom(format!("Unknown ANSI colour: {name}"))
            })?;

        let rgb = parse_hex(&value).ok_or_else(|| {
            <D::Error as de::Error>::custom(format!("Expected #RRGGBB for {name}"))
        })?;

        colors[index] = Some(rgb);
    }

    Ok(colors)
}

fn parse_hex(value: &str) -> Option<Rgb8> {
    let digits = value.strip_prefix('#')?;

    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }

    let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(Rgb8::new(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn parses_theme_colors() {
        let config = Config::parse("[theme]\nbackground = \"#151521\"").unwrap();

        assert_eq!(
            config.theme.colors().background,
            Some(Rgb8::new(21, 21, 33))
        );

        assert_eq!(config.theme.colors().foreground, None);
    }

    #[test]
    fn rejects_invalid_colors() {
        for value in ["#123", "123456", "#GG0000", "#12345678"] {
            assert!(parse_hex(value).is_none());
        }

        assert!(Config::parse("[theme]\ncursor = \"invalid\"").is_err());
    }

    #[test]
    fn missing_theme_preserves_defaults() {
        let config = Config::parse("").unwrap();
        assert_eq!(config.theme.colors(), TerminalColors::default());
    }
}

#[cfg(test)]
mod palette_tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn parses_custom_palette() {
        let config =
            Config::parse("[theme.palette]\nblue = \"#8AA9FF\"\nbright_blue = \"#B3C5FF\"")
                .unwrap();

        let colors = config.theme.colors();
        assert_eq!(colors.ansi[4], Some(Rgb8::new(138, 169, 255)));
        assert_eq!(colors.ansi[12], Some(Rgb8::new(179, 197, 255)));
        assert_eq!(colors.ansi[0], None);
    }

    #[test]
    fn rejects_unknown_palette_colors() {
        assert!(Config::parse("[theme.palette]\nunknown = \"#FFFFFF\"").is_err());
    }

    #[test]
    fn rejects_invalid_palette_colors() {
        assert!(Config::parse("[theme.palette]\nblue = \"invalid\"").is_err());
    }
}
