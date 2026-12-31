// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame view list construction from pane surfaces and chrome canvas.

use std::collections::HashSet;

use crate::app::state::Tab;
use crate::app::state::ids::*;
use crate::app::state::pane_frame::pane_frame;
use crate::gpu::{FrameLayer, FrameView, ViewId};
use crate::panes::PaneId;
use crate::ui::Canvas;

use super::pane_item::PaneItem;

#[allow(clippy::too_many_arguments)]
pub(super) fn build_views<'a>(
    tab: &'a Tab,
    chrome_canvas: Option<&'a Canvas>,
    panes: &[PaneItem],
    rendered: &HashSet<PaneId>,
    width: u32,
    height: u32,
    canvas_dirty: bool,
) -> Vec<FrameView<'a>> {
    let mut views: Vec<FrameView<'a>> = Vec::with_capacity(panes.len() + 1);
    {
        let surfaces = &tab.surfaces;
        for pane in panes {
            let Some(surface) = surfaces.get(&pane.id) else {
                continue;
            };
            let frame = pane_frame(pane.inner, surface.width(), surface.height());
            views.push(FrameView {
                id: pane_surface_view_id(tab.id, pane.id),
                pixels: surface.pixels(),
                rgba: Some(surface.rgba()),
                layer: FrameLayer::Content,
                width: surface.width(),
                height: surface.height(),
                x: frame.x,
                y: frame.y,
                w: frame.width,
                h: frame.height,
                dirty: rendered.contains(&pane.id),
            });
        }
    }
    if let Some(canvas) = chrome_canvas {
        views.push(FrameView {
            id: ViewId::new(VIEW_CHROME_CANVAS),
            pixels: &[],
            rgba: Some(canvas.rgba()),
            layer: FrameLayer::Chrome,
            width: canvas.width(),
            height: canvas.height(),
            x: 0,
            y: 0,
            w: width,
            h: height,
            dirty: canvas_dirty,
        });
    }
    debug_assert!(
        views
            .iter()
            .all(|view| view.id != ViewId::new(VIEW_WINDOW_BG)),
        "window background is now cleared by the compositor"
    );
    views
}
