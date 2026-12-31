// SPDX-License-Identifier: GPL-3.0-or-later

//! Feature configuration validation entry points.

mod content;
mod layout;
mod profiles;
mod security;
mod shortcuts;
mod text;
mod validate;

pub(super) use validate::validate;
