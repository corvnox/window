// SPDX-License-Identifier: GPL-3.0-or-later

//! Software renderer sprite option mapping from UI config.

use corvnox_render::RenderOptions;

use crate::config::WindowConfig;

/// Maps `[ui.rendering]` glyph toggles to software renderer sprite options.
pub(crate) fn render_options(config: &WindowConfig) -> RenderOptions {
    let rendering = config.ui.rendering;
    RenderOptions {
        prefer_font: rendering.prefer_font,
        box_drawing: rendering.box_drawing,
        block_elements: rendering.block_elements,
        braille: rendering.braille,
    }
}
