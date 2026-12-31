// SPDX-License-Identifier: GPL-3.0-or-later

//! Exact modifier combinations accepted by host shortcuts.

use winit::keyboard::ModifiersState;

pub(super) fn ctrl_shift(mods: ModifiersState) -> bool {
    mods.control_key() && mods.shift_key() && !mods.alt_key() && !mods.super_key()
}

pub(super) fn ctrl_only(mods: ModifiersState) -> bool {
    mods.control_key() && !mods.alt_key() && !mods.super_key()
}

pub(super) fn plain(mods: ModifiersState) -> bool {
    !mods.control_key() && !mods.shift_key() && !mods.alt_key() && !mods.super_key()
}

pub(super) fn ctrl_alt(mods: ModifiersState) -> bool {
    mods.control_key() && mods.alt_key() && !mods.shift_key() && !mods.super_key()
}
