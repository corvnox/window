// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome cache signature hashing split by layout, tabs and overlays.

mod chrome;
mod overlays;
mod tabs;

pub(super) use chrome::chrome_signature;
