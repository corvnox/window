// SPDX-License-Identifier: GPL-3.0-or-later

//! Window background and transparency appearance schema (`[ui.window]`).

mod appearance;
mod background;
mod transparency;

pub use appearance::WindowAppearanceConfig;
pub use background::BackgroundMode;
pub use transparency::{TransparencyConfig, TransparencyFallback};
