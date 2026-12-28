// SPDX-License-Identifier: GPL-3.0-or-later

use std::num::NonZeroU32;
use std::rc::Rc;

use crate::context_menu::ContextMenu;
use crate::scrollbar::Scrollbar;
use crate::search_panel::SearchOverlay;
use crate::selection::Selection;
use corvnox_render::{CellMetrics, GlyphRasterizer, Rgb8, Surface as Frame};
use softbuffer::{Context, SoftBufferError, Surface};
use winit::dpi::PhysicalSize;
use winit::window::Window;

pub(crate) struct Overlays<'a> {
    pub(crate) selection: Option<(Selection, CellMetrics, usize)>,
    pub(crate) scrollbar: Option<(Scrollbar, Rgb8, bool)>,
    pub(crate) menu: Option<&'a ContextMenu>,
    pub(crate) search: Option<SearchOverlay<'a>>,
    pub(crate) font: Option<&'a mut dyn GlyphRasterizer>,
}

pub(crate) struct Display {
    surface: Surface<Rc<Window>, Rc<Window>>,
    _context: Context<Rc<Window>>,
}

impl Display {
    pub(crate) fn new(window: Rc<Window>) -> Result<Self, SoftBufferError> {
        let context = Context::new(Rc::clone(&window))?;
        let surface = Surface::new(&context, window)?;

        Ok(Self {
            surface,
            _context: context,
        })
    }

    pub(crate) fn present(
        &mut self,
        frame: &Frame,
        size: PhysicalSize<u32>,
        background: Rgb8,
        overlays: Overlays<'_>,
    ) -> Result<(), SoftBufferError> {
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };

        self.surface.resize(width, height)?;

        let mut buffer = self.surface.buffer_mut()?;
        copy_frame(frame, &mut buffer, width.get() as usize, background);

        if let Some((selection, metrics, cols)) = overlays.selection {
            selection.paint(
                &mut buffer,
                width.get() as usize,
                (frame.width(), frame.height()),
                metrics,
                cols,
            );
        }
        if let Some((bar, accent, dragging)) = overlays.scrollbar {
            bar.paint(
                &mut buffer,
                width.get() as usize,
                background,
                accent,
                dragging,
            );
        }

        if let Some(search) = overlays.search {
            search.paint(&mut buffer, width.get() as usize, overlays.font);
        } else if let Some(menu) = overlays.menu {
            menu.paint(&mut buffer, width.get() as usize, overlays.font);
        }

        buffer.present()
    }
}

fn copy_frame(frame: &Frame, buffer: &mut [u32], width: usize, background: Rgb8) {
    if width == 0 {
        return;
    }

    let background = pack(background);
    let stride = frame.width() as usize;

    if stride == 0 {
        buffer.fill(background);
        return;
    }

    let mut source_rows = frame.pixels().chunks(stride);

    for destination in buffer.chunks_mut(width) {
        if let Some(source) = source_rows.next() {
            let count = source.len().min(destination.len());
            let (visible, remaining) = destination.split_at_mut(count);

            for (pixel, target) in source.iter().zip(visible) {
                *target = pack(*pixel);
            }

            remaining.fill(background);
        } else {
            destination.fill(background);
        }
    }
}

fn pack(color: Rgb8) -> u32 {
    (u32::from(color.r) << 16) | (u32::from(color.g) << 8) | u32::from(color.b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_format_preserves_rgb() {
        assert_eq!(pack(Rgb8::new(0x12, 0x34, 0x56)), 0x00123456,);
    }
}

#[cfg(test)]
mod presentation_tests {
    use super::*;

    #[test]
    fn fills_uncovered_margins_with_background() {
        let fg = Rgb8::new(200, 100, 50);
        let bg = Rgb8::new(21, 21, 33);
        let frame = Frame::new(2, 1, fg).unwrap();
        let mut buffer = [0; 6];

        copy_frame(&frame, &mut buffer, 3, bg);

        assert_eq!(
            buffer,
            [pack(fg), pack(fg), pack(bg), pack(bg), pack(bg), pack(bg)]
        );
    }

    #[test]
    fn clips_frames_larger_than_window() {
        let fg = Rgb8::new(200, 100, 50);
        let bg = Rgb8::new(21, 21, 33);
        let frame = Frame::new(3, 2, fg).unwrap();
        let mut buffer = [0; 2];

        copy_frame(&frame, &mut buffer, 2, bg);

        assert_eq!(buffer, [pack(fg), pack(fg)]);
    }
}

#[cfg(test)]
mod presentation_benchmarks {
    use super::*;
    use std::hint::black_box;
    use std::time::Instant;

    fn legacy_copy(frame: &Frame, buffer: &mut [u32], width: usize) {
        buffer.fill(0);

        for (source, destination) in frame
            .pixels()
            .chunks(frame.width() as usize)
            .zip(buffer.chunks_mut(width))
        {
            for (pixel, target) in source.iter().zip(destination) {
                *target = pack(*pixel);
            }
        }
    }

    #[test]
    #[ignore = "manual performance benchmark"]
    fn presentation_copy_benchmark() -> Result<(), Box<dyn std::error::Error>> {
        const SAMPLES: usize = 100;
        let bg = Rgb8::new(0, 0, 0);

        for (width, height) in [(800_u32, 480_u32), (1600, 960)] {
            let frame = Frame::new(width - 8, height - 8, Rgb8::new(21, 21, 33))?;

            let count = width as usize * height as usize;
            let mut buffer = vec![0; count];
            let mut reference = vec![0; count];

            legacy_copy(&frame, &mut reference, width as usize);
            copy_frame(&frame, &mut buffer, width as usize, bg);

            assert_eq!(buffer, reference);
            drop(reference);

            let mut old = 0.0;
            let mut new = 0.0;

            for sample in 0..SAMPLES {
                let order = if sample % 2 == 0 {
                    [false, true]
                } else {
                    [true, false]
                };

                for optimized in order {
                    let start = Instant::now();

                    if optimized {
                        copy_frame(&frame, &mut buffer, width as usize, bg);
                    } else {
                        legacy_copy(&frame, &mut buffer, width as usize);
                    }

                    let _ = black_box(buffer.as_slice());
                    let elapsed = start.elapsed().as_secs_f64() * 1000.0;

                    if optimized {
                        new += elapsed;
                    } else {
                        old += elapsed;
                    }
                }
            }

            println!(
                "{width}x{height} px | before: {:.3} ms | after: {:.3} ms",
                old / SAMPLES as f64,
                new / SAMPLES as f64
            );
        }

        Ok(())
    }
}
