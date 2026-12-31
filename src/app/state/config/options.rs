// SPDX-License-Identifier: GPL-3.0-or-later

//! Software renderer option mapping from UI, cursor and motion config.

use corvnox_render::{CursorBlink, RenderOptions};

use crate::config::{CursorStyle, WindowConfig};

/// Maps `[ui.rendering]`, `[cursor]` and `[motion]` to renderer options.
pub(crate) fn render_options(config: &WindowConfig) -> RenderOptions {
    let rendering = config.ui.rendering;
    RenderOptions {
        prefer_font: rendering.prefer_font,
        box_drawing: rendering.box_drawing,
        block_elements: rendering.block_elements,
        braille: rendering.braille,
        cursor_blink: cursor_blink(config),
    }
}

fn cursor_blink(config: &WindowConfig) -> CursorBlink {
    let reduced = config.motion.respect_reduced_motion && config.motion.reduced;
    if !config.cursor.blink || reduced {
        return CursorBlink::Steady;
    }
    match config.cursor.style {
        CursorStyle::Compress => CursorBlink::Compress,
        CursorStyle::Blink => CursorBlink::Blink,
        CursorStyle::Steady => CursorBlink::Steady,
        CursorStyle::Expand => CursorBlink::Expand,
    }
}
