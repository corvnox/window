// SPDX-License-Identifier: GPL-3.0-or-later

//! Active-tab indicator metrics and painting shared by the chrome renderer.
//!
//! Skin data decides the indicator kind ([`AccentPosition`]); this module owns
//! the compact geometry and drawing so the host painter stays declarative.

mod metrics;
mod paint;
#[cfg(test)]
mod tests;

pub(crate) use metrics::{IndicatorMetrics, indicator_metrics, indicator_reserve};
pub(crate) use paint::paint_active_indicator;
