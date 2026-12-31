// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure per-tab color rule compilation and resolution.
//!
//! Precedence is: global `[ui.tabs]` color overrides, then every matching
//! `[[ui.tabs.color_rules]]` entry in order (later rules override individual
//! fields), then a manual per-tab override. Resolution produces straight RGBA
//! [`Color`] overrides; painting applies theme/skin fallbacks for missing
//! fields.

mod glob;
mod overrides;
mod rule;
mod rules;
#[cfg(test)]
mod tests;

pub use overrides::TabColorOverride;
pub use rules::TabColorRules;
