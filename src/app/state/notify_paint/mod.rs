// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation modal and notification center painting.

mod center;
mod confirm;
mod panel;

#[cfg(test)]
mod tests;

pub(crate) use center::paint_notifications_overlay;
pub(crate) use confirm::paint_confirm_overlay;
