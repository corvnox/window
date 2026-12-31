// SPDX-License-Identifier: GPL-3.0-or-later

//! Visibility and pixel-slice validation for frame views.

use crate::error::WindowError;

use super::super::frame::FrameView;

/// Whether a frame view has non-zero source and destination dimensions.
#[must_use]
pub fn is_visible(view: &FrameView<'_>) -> bool {
    view.width > 0 && view.height > 0 && view.w > 0 && view.h > 0
}

/// Validates that a visible view's pixel slice matches its dimensions.
pub fn validate_view(view: &FrameView<'_>) -> Result<(), WindowError> {
    if !is_visible(view) {
        return Ok(());
    }
    let expected = (view.width as usize)
        .checked_mul(view.height as usize)
        .ok_or_else(|| WindowError::Graphics("frame dimensions overflow".to_owned()))?;
    if let Some(rgba) = view.rgba {
        let expected_bytes = expected
            .checked_mul(4)
            .ok_or_else(|| WindowError::Graphics("frame dimensions overflow".to_owned()))?;
        if rgba.len() != expected_bytes {
            return Err(WindowError::Graphics(format!(
                "frame RGBA byte count {} does not match {}x{}",
                rgba.len(),
                view.width,
                view.height
            )));
        }
        return Ok(());
    }
    if view.pixels.len() != expected {
        return Err(WindowError::Graphics(format!(
            "frame pixel count {} does not match {}x{}",
            view.pixels.len(),
            view.width,
            view.height
        )));
    }
    Ok(())
}
