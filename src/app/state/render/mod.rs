// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame composition: cached pane surfaces, chrome layers and presentation.

mod frame;
mod highlight;
mod jobs;
mod pane_item;
mod parallel;
mod serial;
mod surface_match;
mod surfaces;
mod views;

#[cfg(test)]
mod tests;

pub(crate) use pane_item::PaneItem;
