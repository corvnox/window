// SPDX-License-Identifier: GPL-3.0-or-later

//! Declarative plugin surfaces with capability/limits model (no native ABI).

mod model;
mod register;
mod registry;
mod sanitize;

#[cfg(test)]
mod tests;

pub use model::{PluginSurface, SurfaceKind, SurfaceWidget, WidgetCapability};
pub use registry::PluginRegistry;
