// SPDX-License-Identifier: GPL-3.0-or-later

//! Dependency-free AT-SPI bridge seam (snapshot/tree mapping + adapter trait).
//!
//! The default build has no D-Bus dependency. A real AT-SPI adapter belongs
//! out-of-process or behind an optional feature; this module maps the live
//! [`AccessibilityTree`] into flat AT-SPI-style updates and provides a sink
//! trait implementations can forward over D-Bus, a socket or JSON lines.

mod adapter;
mod map;
mod model;
mod role;

#[cfg(test)]
mod tests;

pub use adapter::{BridgeAdapter, MemoryBridge, TextBridge};
pub use map::map_tree;
pub use model::{AtspiNode, AtspiTree};
pub use role::atspi_role;
