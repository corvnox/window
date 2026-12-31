// SPDX-License-Identifier: GPL-3.0-or-later

//! UI text line measurement.

use fonts::graphemes;

use crate::ui::text::text_width;

use super::model::{MAX_UI_CLUSTERS, UiFont};

impl UiFont {
    /// Measures the advance width of one line of `text`.
    pub fn measure(&mut self, text: &str) -> u32 {
        let Some(engine) = self.engine.as_mut() else {
            return text_width(text, self.fallback_scale);
        };
        let mut pen = 0.0_f32;
        for (count, cluster) in graphemes(text).enumerate() {
            if count >= MAX_UI_CLUSTERS || cluster.starts_with(['\n', '\r']) {
                break;
            }
            if let Some(glyph) = engine.glyph_cluster(cluster) {
                pen += glyph.advance.max(0.0);
            }
        }
        pen.round().max(0.0) as u32
    }
}
