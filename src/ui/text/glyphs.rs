// SPDX-License-Identifier: GPL-3.0-or-later

//! Self-contained 5x7 glyph table and clustered glyph lookup.

pub(super) const GLYPH_WIDTH: u32 = 5;
pub(super) const GLYPH_HEIGHT: u32 = 7;
pub(super) const GLYPH_ADVANCE: u32 = 6;
pub(super) const MAX_SCALE: u32 = 8;
pub(super) const MAX_TEXT_CHARS: usize = 256;
const QUESTION_INDEX: usize = b'?' as usize - 0x20;

#[rustfmt::skip]
const GLYPHS: [u64; 95] = [
    0x000000000, 0x100421084, 0x00000014a, 0x295f57d4a, 0x13c5751e4, 0x4e6820b39, 0x36554524c,
    0x000000084, 0x088842082, 0x208210888, 0x009575480, 0x0084f9080, 0x208400000, 0x0000f8000,
    0x318000000, 0x410820841, 0x3a39ace2e, 0x388421184, 0x7d041062e, 0x78217043e, 0x085f928c2,
    0x3a210fa1f, 0x3a31f4106, 0x21082083f, 0x3a317462e, 0x30417c62e, 0x018c03180, 0x208c03180,
    0x088882082, 0x001f07c00, 0x208208888, 0x10041062e, 0x3a17ade2e, 0x463f8c544, 0x7a31f463e,
    0x3a308422e, 0x72518c65c, 0x7e10f421f, 0x4210f421f, 0x3a31bc22e, 0x4631fc631, 0x38842108e,
    0x324210847, 0x4654c5251, 0x7e1084210, 0x4631ad771, 0x46319d731, 0x3a318c62e, 0x4210f463e,
    0x36558c62e, 0x4654f463e, 0x3a217422e, 0x10842109f, 0x3a318c631, 0x11518c631, 0x4775ac631,
    0x462a22a31, 0x108422a31, 0x7e082083f, 0x39084210e, 0x044222110, 0x38421084e, 0x000004544,
    0x7c0000000, 0x000000088, 0x3e2f0b800, 0x7a318fa10, 0x3a1083800, 0x3e318bc21, 0x3a1f8b800,
    0x210843906, 0x382f8c5c0, 0x46318fa10, 0x388423004, 0x324210802, 0x4a98a4a10, 0x38842108c,
    0x56b5ae800, 0x46318f800, 0x3a318b800, 0x43d18c7c0, 0x05f18c5e0, 0x4210cd800, 0x782e83c00,
    0x190847908, 0x3e318c400, 0x11518c400, 0x2ab58c400, 0x454454400, 0x382f8c620, 0x7d0417c00,
    0x088441082, 0x108421084, 0x208411088, 0x0002aa000,
];

const QUESTION_GLYPH: u64 = GLYPHS[QUESTION_INDEX];

pub(super) fn clamp_scale(scale: u32) -> u32 {
    scale.clamp(1, MAX_SCALE)
}

pub(super) fn line_width(chars: usize, scale: u32) -> u32 {
    if chars == 0 {
        return 0;
    }
    u32::try_from(chars)
        .ok()
        .and_then(|chars| chars.checked_mul(GLYPH_ADVANCE))
        .and_then(|value| value.checked_sub(1))
        .and_then(|value| value.checked_mul(scale))
        .unwrap_or(u32::MAX)
}

pub(super) fn glyph_for_cluster(cluster: &str) -> u64 {
    let mut chars = cluster.chars();
    let Some(ch) = chars.next() else {
        return QUESTION_GLYPH;
    };
    if chars.next().is_some() {
        return QUESTION_GLYPH;
    }
    let code = u32::from(ch);
    if !(0x20..=0x7E).contains(&code) {
        return QUESTION_GLYPH;
    }
    let Ok(index) = usize::try_from(code - 0x20) else {
        return QUESTION_GLYPH;
    };
    GLYPHS.get(index).copied().unwrap_or(QUESTION_GLYPH)
}
