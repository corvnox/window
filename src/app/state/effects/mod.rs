// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor trail tracking, effect frame construction and scheduling helpers.
//!
//! Cursor rectangles are derived from the active pane's terminal cursor cell
//! in window pixels and converted to top-left-origin UV edges
//! `[min_x, max_x, max_y, min_y]`, matching the `x-trail` shader contract.
//! The trail tracker keeps the current and previous edges plus a monotonic
//! change timestamp in seconds (`<= 0` disables the trail effect).

mod event;
mod frame;
mod geometry;
mod state;
mod trail;
mod wake;

#[cfg(test)]
mod tests_geometry;
#[cfg(test)]
mod tests_trail;

pub(crate) use trail::CursorTrailTracker;
pub(crate) use wake::next_effects_wake;
