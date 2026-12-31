// SPDX-License-Identifier: GPL-3.0-or-later

//! Active-pane scrollbar hit testing and drag state.
//!
//! Geometry adapted from the `lnn882700-code` window contribution.

mod mouse;
mod state;

pub(crate) use state::ScrollbarDrag;
