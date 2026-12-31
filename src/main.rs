// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry point for the Corvnox desktop window host (thin wrapper).

use window::cli::CliOptions;
use window::{AppOptions, WindowError};

fn main() {
    if let Err(error) = run() {
        eprintln!("window: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), WindowError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = CliOptions::parse(&args)?;
    if options.help {
        print!("{}", CliOptions::help());
        return Ok(());
    }
    if options.version {
        print!("{}", CliOptions::version());
        return Ok(());
    }
    window::run(AppOptions {
        smoke: options.smoke,
        config: options.config,
        detached_tab: options.detached_tab,
    })
}
