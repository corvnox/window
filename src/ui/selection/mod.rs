// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure mouse selection state for terminal panes.
//!
//! [`Selection`] stores drag endpoints in cell coordinates. Endpoints stay
//! independent of OS events and of `corvnox-kernel`; text extraction goes
//! through [`SelectionSource`], which [`super::ScreenSource`] adapts to the
//! active kernel screen; [`super::paint_selection`] draws the highlight.
//! Selection ranges are inclusive and ordered row-major: rows between the
//! endpoints are fully covered, while the first/last rows use the endpoint
//! columns.

mod clamp;
mod source;
mod state;
#[cfg(test)]
mod tests;
mod text;

pub use source::SelectionSource;
pub use state::Selection;
