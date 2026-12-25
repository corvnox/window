// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

mod event_loop;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    event_loop::run()
}
