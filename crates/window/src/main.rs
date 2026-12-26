// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

mod config;
mod display;
mod event_loop;
mod font;
mod keyboard;
mod session_bridge;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    event_loop::run()
}
