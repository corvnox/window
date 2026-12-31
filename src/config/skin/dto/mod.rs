// SPDX-License-Identifier: GPL-3.0-or-later

//! Serde TOML DTOs for custom skin files and conversion to [`SkinDefinition`].
//!
//! Every table uses `serde(default, deny_unknown_fields)`; omitted fields
//! inherit the built-in kitty profile. Style enums are parsed from strings via
//! the `corvnox_skins` `FromStr` implementations, then the whole definition is
//! validated with [`SkinDefinition::validate`].

mod convert;
mod definition;
mod schema;
mod style;

pub use convert::parse_skin;
