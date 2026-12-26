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
}

impl ThemeConfig {
    pub(crate) fn colors(&self) -> TerminalColors {
        TerminalColors {
            foreground: self.foreground,
            background: self.background,
            cursor: self.cursor,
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
