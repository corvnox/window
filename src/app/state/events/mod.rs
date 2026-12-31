// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel `CoreEvent` handling: bounded per-pane metadata and side-effect plans.
//!
//! All terminal output is untrusted. Text from the kernel is sanitized and
//! capped again here; protocol side effects (OSC 52 clipboard, user attention,
//! protocol replies) are returned as [`EventEffect`] values so the pump can
//! apply them without logging payloads. Hyperlinks are stored only: the host
//! never auto-opens them.

mod apply;
mod report;
mod sanitize;
mod status;
mod tab;
mod types;

#[cfg(test)]
mod tests;

pub(crate) use apply::apply_event;
pub(crate) use report::EventEffect;
pub(crate) use status::{a11y_details, status_details};
pub(crate) use types::{PaneEvents, TabEvents};
