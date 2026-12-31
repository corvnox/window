// SPDX-License-Identifier: GPL-3.0-or-later

//! Embedded WGSL prelude source.

/// Complete WGSL prelude, including the `@fragment` wrapper calling
/// `effect_main`.
pub const PRELUDE: &str = include_str!("prelude.wgsl");
