// SPDX-License-Identifier: GPL-3.0-or-later

use winit::keyboard::{Key, KeyCode, ModifiersState, NativeKeyCode, PhysicalKey};

pub(super) const CTRL_SHIFT: ModifiersState = ModifiersState::CONTROL.union(ModifiersState::SHIFT);

pub(super) fn character(text: &str) -> Key {
    Key::Character(text.into())
}

pub(super) fn unidentified() -> PhysicalKey {
    PhysicalKey::Unidentified(NativeKeyCode::Unidentified)
}

pub(super) fn physical(code: KeyCode) -> PhysicalKey {
    PhysicalKey::Code(code)
}
