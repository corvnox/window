// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in skin name list used for cycling.

use crate::config::SkinId;

pub(super) fn builtin_skin_names() -> Vec<String> {
    SkinId::ALL
        .iter()
        .map(|skin| skin.as_str().to_owned())
        .collect()
}
