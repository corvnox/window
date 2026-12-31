// SPDX-License-Identifier: GPL-3.0-or-later

//! Live config application: metrics, fonts, theme, chrome, titlebar, opacity.

mod access;
mod apply;
mod font;
mod metrics;
mod options;

#[cfg(test)]
mod tests_cursor;
#[cfg(test)]
mod tests_fonts;
#[cfg(test)]
mod tests_metrics;
#[cfg(test)]
mod tests_options;

pub(crate) use metrics::metrics_and_glyphs;
pub(super) use options::render_options;
