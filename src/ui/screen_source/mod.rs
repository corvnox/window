// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapts a `corvnox-kernel` [`Screen`] to [`SelectionSource`].

mod source;
#[cfg(test)]
mod tests;
mod view;

pub use view::ScreenSource;
