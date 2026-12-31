// SPDX-License-Identifier: GPL-3.0-or-later

//! Line-oriented `.pipeline` parser with bounded collections and typed errors.

mod attach;
mod curve;
mod entry;
mod events;
mod group_builder;
mod lifecycle;
mod names;
mod parser;
mod reverse;
mod shaders;
mod stop;
mod textures;
mod timing;
mod tokens;
mod vars;

pub use entry::parse_pipeline;
