// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

mod clipboard;
mod config;
mod context_menu;
mod display;
mod event_loop;
mod font;
mod keyboard;
mod overlay;
mod scrollbar;
mod search;
mod search_panel;
mod selection;
mod session_bridge;
mod viewport;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    event_loop::run()
}
