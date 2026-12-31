// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick terminal / dropdown (quake) state and geometry model.

mod geometry;
mod state;

#[cfg(test)]
mod tests;

pub use geometry::QuakeGeometry;
pub use state::QuakeState;
