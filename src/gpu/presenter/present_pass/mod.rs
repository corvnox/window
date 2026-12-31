// SPDX-License-Identifier: GPL-3.0-or-later

//! Final present pass: scene texture to swapchain with opacity and alpha mode.

mod draw;
mod globals;
mod layout;
mod pipeline;
mod state;

#[cfg(test)]
mod tests;

pub(crate) use state::PresentPass;
