// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::runtime::frame::FX_DATA_BYTES;

pub(super) fn read_f32(bytes: &[u8; FX_DATA_BYTES], offset: usize) -> f32 {
    let mut raw = [0_u8; 4];
    raw.copy_from_slice(&bytes[offset..offset + 4]);
    f32::from_le_bytes(raw)
}
