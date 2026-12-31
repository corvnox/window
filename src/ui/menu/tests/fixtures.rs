// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::MenuEntry;

pub(super) fn entries() -> &'static [MenuEntry] {
    corvnox_skins::menu_entries(corvnox_skins::SkinId::Kitty)
}
