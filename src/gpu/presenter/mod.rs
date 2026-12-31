// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu surface presenter: uploads frames through the compositor and presents.

mod effects;
mod effects_control;
mod frame;
mod material_control;
mod opacity;
mod present;
mod present_pass;
mod render;
mod state;
mod surface;

pub use state::GpuPresenter;
