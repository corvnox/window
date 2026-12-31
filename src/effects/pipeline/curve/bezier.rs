// SPDX-License-Identifier: GPL-3.0-or-later

//! Cubic Bezier solver for CSS timing curves.

pub(super) fn cubic_bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    let mut u = t;
    for _ in 0..32 {
        let x = bezier_component(u, x1, x2);
        if (x - t).abs() < 1.0e-6 {
            break;
        }
        if x < t {
            low = u;
        } else {
            high = u;
        }
        u = (low + high) * 0.5;
    }
    bezier_component(u, y1, y2)
}

fn bezier_component(u: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - u;
    let a = 3.0 * inv * inv * u * p1;
    let b = 3.0 * inv * u * u * p2;
    a + b + u * u * u
}
