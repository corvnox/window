// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu resource layouts and guarded shader pipeline compilation.

mod info;
mod layout;
mod pipeline;

pub use layout::{create_bind_group_layout, create_pipeline_layout};
pub use pipeline::compile_pipeline;
