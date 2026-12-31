// SPDX-License-Identifier: GPL-3.0-or-later

//! Style string parsing with field-specific errors.

use std::str::FromStr;

use corvnox_skins::ParseStyleError;

use crate::config::ConfigError;

pub(super) fn parse_style<T>(field: &str, raw: Option<&str>, default: T) -> Result<T, ConfigError>
where
    T: FromStr<Err = ParseStyleError>,
{
    match raw {
        None => Ok(default),
        Some(value) => value.parse::<T>().map_err(|error| {
            ConfigError::new(format!("{field}: invalid style {value:?}: {error}"))
        }),
    }
}
