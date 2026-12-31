// SPDX-License-Identifier: GPL-3.0-or-later

//! Effect event name parsing and color conversion.

use corvnox_render::Rgb8;

use crate::effects::{EffectEvent, srgb8_to_linear};

/// Parses a `user:<name>` effect event name.
pub(crate) fn user_effect_event(name: &str) -> Option<EffectEvent> {
    let token = format!("user:{name}");
    EffectEvent::parse(&token).ok()
}

pub(super) fn color_to_linear(color: Rgb8, alpha: f32) -> [f32; 4] {
    srgb8_to_linear([color.r, color.g, color.b], alpha)
}
