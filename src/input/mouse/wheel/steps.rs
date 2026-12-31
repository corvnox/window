// SPDX-License-Identifier: GPL-3.0-or-later

//! Wheel delta-to-step quantization and event accumulation.

use corvnox_input::{MouseButton as TerminalButton, MouseEvent, MouseEventKind};
use corvnox_types::{CellPos, Modifiers};

/// Pixel delta that produces one wheel event from a touchpad scroll.
pub(super) const WHEEL_PIXEL_STEP: f64 = 40.0;
/// Upper bound on wheel events emitted for one scroll delta axis.
const MAX_WHEEL_EVENTS: i32 = 8;

pub(super) fn line_steps(value: f32) -> i32 {
    if !value.is_finite() || value.abs() < 0.5 {
        return 0;
    }
    let steps = value.abs().round().min(MAX_WHEEL_EVENTS as f32) as i32;
    if value > 0.0 { steps } else { -steps }
}

pub(super) fn pixel_steps(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let magnitude = (value.abs() / WHEEL_PIXEL_STEP).floor();
    if magnitude < 1.0 {
        return 0;
    }
    let steps = magnitude.min(f64::from(MAX_WHEEL_EVENTS)) as i32;
    if value > 0.0 { steps } else { -steps }
}

pub(super) fn push_steps(
    events: &mut Vec<MouseEvent>,
    steps: i32,
    negative: TerminalButton,
    positive: TerminalButton,
    cell: CellPos,
    pixel: (u32, u32),
    modifiers: Modifiers,
) {
    let button = match steps.cmp(&0) {
        std::cmp::Ordering::Less => negative,
        std::cmp::Ordering::Equal => return,
        std::cmp::Ordering::Greater => positive,
    };
    for _ in 0..steps.unsigned_abs() {
        events.push(MouseEvent {
            kind: MouseEventKind::Press,
            button,
            position: cell,
            pixel: Some(pixel),
            modifiers,
        });
    }
}
