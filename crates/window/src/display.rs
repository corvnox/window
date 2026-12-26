// SPDX-License-Identifier: GPL-3.0-or-later

use std::num::NonZeroU32;
use std::rc::Rc;

use corvnox_render::{Rgb8, Surface as Frame};
use softbuffer::{Context, SoftBufferError, Surface};
use winit::dpi::PhysicalSize;
use winit::window::Window;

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
    ) -> Result<(), SoftBufferError> {
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };

        self.surface.resize(width, height)?;

        let mut buffer = self.surface.buffer_mut()?;
        buffer.fill(0);

        let stride = frame.width() as usize;

        if stride != 0 {
            for (source, destination) in frame
                .pixels()
                .chunks(stride)
                .zip(buffer.chunks_mut(width.get() as usize))
            {
                for (pixel, target) in source.iter().zip(destination) {
                    *target = pack(*pixel);
                }
            }
        }

        buffer.present()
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
