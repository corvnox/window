// SPDX-License-Identifier: GPL-3.0-or-later

//! Shape validation and ratio clamping.

use super::model::PaneShape;

pub(super) fn sanitize(shape: &mut PaneShape, max_panes: usize) -> bool {
    let mut seen = Vec::new();
    sanitize_node(shape, max_panes, &mut seen)
}

fn sanitize_node(shape: &mut PaneShape, max_panes: usize, seen: &mut Vec<usize>) -> bool {
    match shape {
        PaneShape::Leaf(index) => {
            if *index != seen.len() || seen.len() >= max_panes {
                return false;
            }
            seen.push(*index);
            true
        }
        PaneShape::Split {
            ratio,
            first,
            second,
            ..
        } => {
            *ratio = if ratio.is_finite() {
                ratio.clamp(0.1, 0.9)
            } else {
                0.5
            };
            sanitize_node(first, max_panes, seen) && sanitize_node(second, max_panes, seen)
        }
    }
}
