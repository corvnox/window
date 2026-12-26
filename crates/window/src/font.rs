// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::FontConfig;
use corvnox_render::{CellMetrics, GlyphRasterizer};
use fontdue::{Font, FontSettings};
use std::{collections::HashMap, error::Error, fs, io::Read};

type GlyphKey = (char, u32, u32, bool);

pub(crate) struct ScalableFont {
    face: Font,
    pixels: f32,
    baseline: i32,
    cache: HashMap<GlyphKey, Vec<u8>>,
}

impl ScalableFont {
    pub(crate) fn load(config: &FontConfig) -> Result<(CellMetrics, Option<Self>), Box<dyn Error>> {
        let Some(path) = config.path.as_ref() else {
            return Ok((
                CellMetrics::new(config.size.div_ceil(2), config.size, config.padding)?,
                None,
            ));
        };

        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(32 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;

        if bytes.len() > 32 * 1024 * 1024 {
            return Err("Font file too large".into());
        }

        let face = Font::from_bytes(bytes, FontSettings::default())?;
        let pixels = config.size as f32;
        let line = face
            .horizontal_line_metrics(pixels)
            .ok_or("Invalid font metrics")?;
        let width = face.metrics('M', pixels).advance_width.ceil();
        let baseline = line.ascent.ceil();
        let height = line
            .new_line_size
            .ceil()
            .max(baseline - line.descent.floor());

        if !(1.0..=128.0).contains(&width)
            || !(1.0..=128.0).contains(&height)
            || !(0.0..=height).contains(&baseline)
        {
            return Err("Invalid font dimensions".into());
        }

        let metrics = CellMetrics::new(width as u32, height as u32, config.padding)?;

        Ok((
            metrics,
            Some(Self {
                face,
                pixels,
                baseline: baseline as i32,
                cache: HashMap::new(),
            }),
        ))
    }

    fn make_mask(&self, ch: char, width: u32, height: u32, bold: bool) -> Option<Vec<u8>> {
        let bounds = self.face.metrics(ch, self.pixels);
        if bounds.width > 512 || bounds.height > 512 {
            return None;
        }

        let (glyph, bitmap) = self.face.rasterize(ch, self.pixels);
        let mut mask = vec![0_u8; (width * height) as usize];
        let left = glyph.xmin + (width as i32 - glyph.advance_width.round() as i32) / 2;
        let top = self.baseline - glyph.ymin - glyph.height as i32;

        for sy in 0..glyph.height {
            for sx in 0..glyph.width {
                let x = left + sx as i32;
                let y = top + sy as i32;

                if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                    continue;
                }

                let alpha = bitmap[sy * glyph.width + sx];
                let index = y as usize * width as usize + x as usize;
                mask[index] = mask[index].max(alpha);

                if bold && x + 1 < width as i32 {
                    mask[index + 1] = mask[index + 1].max(alpha);
                }
            }
        }
        Some(mask)
    }
}

impl GlyphRasterizer for ScalableFont {
    fn rasterize(&mut self, text: &str, width: u32, height: u32, bold: bool) -> Option<&[u8]> {
        let mut chars = text.chars();
        let ch = chars.next()?;

        if chars.next().is_some()
            || !self.face.has_glyph(ch)
            || width == 0
            || height == 0
            || width > 256
            || height > 128
        {
            return None;
        }

        let key = (ch, width, height, bold);

        if !self.cache.contains_key(&key) {
            if self.cache.len() >= 512 {
                self.cache.clear();
            }
            let mask = self.make_mask(ch, width, height, bold)?;
            self.cache.insert(key, mask);
        }

        self.cache.get(&key).map(Vec::as_slice)
    }
}
