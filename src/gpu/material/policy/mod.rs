// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure configuration-to-material policy and effective opacity helpers.

mod describe;
mod opacity;
mod request;

#[cfg(test)]
mod tests;

pub(crate) use describe::describe_material;
pub(crate) use opacity::{effective_background_opacity, effective_global_opacity};
pub use request::{glass_for_config, material_request, window_needs_transparency};
