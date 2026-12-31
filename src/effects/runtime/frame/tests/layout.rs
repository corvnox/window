// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::read_f32;
use crate::effects::runtime::frame::{EffectFrame, pack_fx_data};

#[test]
fn fx_data_layout_matches_prelude_documentation() {
    let frame = EffectFrame {
        now_ms: 1234,
        timestamp: 1.5,
        cursor_color: [0.1, 0.2, 0.3, 0.4],
        cursor_trail_color: [0.5, 0.6, 0.7, 0.8],
        cursor_trail_edge: [0.01, 0.02, 0.03, 0.04],
        cursor_trail_prev_edge: [0.05, 0.06, 0.07, 0.08],
        cursor_trail_change_time: 1.25,
        mouse_pos: [320.0, 240.0],
    };
    let packed = pack_fx_data(&frame, 0.75, 0.5, [800.0, 600.0]);
    assert_eq!(read_f32(&packed, 0), 800.0);
    assert_eq!(read_f32(&packed, 4), 600.0);
    assert_eq!(read_f32(&packed, 8), 1.5);
    assert_eq!(read_f32(&packed, 12), 0.75);
    assert_eq!(read_f32(&packed, 16), 0.5);
    assert!(packed[20..32].iter().all(|byte| *byte == 0));
    assert_eq!(read_f32(&packed, 32), 0.1);
    assert_eq!(read_f32(&packed, 44), 0.4);
    assert_eq!(read_f32(&packed, 48), 0.5);
    assert_eq!(read_f32(&packed, 60), 0.8);
    assert_eq!(read_f32(&packed, 64), 320.0);
    assert_eq!(read_f32(&packed, 68), 240.0);
    assert!(packed[72..80].iter().all(|byte| *byte == 0));
    assert_eq!(read_f32(&packed, 80), 0.01);
    assert_eq!(read_f32(&packed, 92), 0.04);
    assert_eq!(read_f32(&packed, 96), 0.05);
    assert_eq!(read_f32(&packed, 108), 0.08);
    assert_eq!(read_f32(&packed, 112), 1.25);
    assert!(packed[116..128].iter().all(|byte| *byte == 0));
}

#[test]
fn pack_sanitizes_non_finite_and_clamps_progress() {
    let frame = EffectFrame {
        timestamp: f32::NAN,
        cursor_color: [f32::INFINITY, 0.0, 0.0, 1.0],
        ..EffectFrame::default()
    };
    let packed = pack_fx_data(&frame, 2.5, f32::NEG_INFINITY, [10.0, 20.0]);
    assert_eq!(read_f32(&packed, 8), 0.0);
    assert_eq!(read_f32(&packed, 12), 1.0);
    assert_eq!(read_f32(&packed, 16), 0.0);
    assert_eq!(read_f32(&packed, 32), 0.0);
}

#[test]
fn frame_new_derives_timestamp_from_ms() {
    let frame = EffectFrame::new(2500);
    assert_eq!(frame.now_ms, 2500);
    assert!((frame.timestamp - 2.5).abs() < 1.0e-6);
}
