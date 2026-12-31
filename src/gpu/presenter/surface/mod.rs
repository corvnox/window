// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu surface, adapter/device selection and alpha-mode policy.

mod create;
mod policy;
mod state;

#[cfg(test)]
mod tests;

pub(crate) use create::create;
pub(crate) use policy::is_srgb_format;
pub(crate) use state::SurfaceState;
