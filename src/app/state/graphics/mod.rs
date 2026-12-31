// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pane graphics pipeline helpers: kernel events to image store and render
//! image layers.

mod layers;
mod store;

#[cfg(test)]
mod tests;

pub(crate) use layers::image_layers;
pub(crate) use store::{handle_kernel_event, new_store};
