// SPDX-License-Identifier: GPL-3.0-or-later

//! Window AppState definition and supporting operations.

mod access;
mod action;
mod activity;
mod cursor;
mod geometry;
mod init;
mod input;
mod metrics;
mod model;
mod new;
mod pane_info;
mod title;
mod zoom;

pub use model::AppState;

pub(crate) use geometry::grid_for;
