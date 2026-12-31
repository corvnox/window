// SPDX-License-Identifier: GPL-3.0-or-later

//! Desktop GUI host for Corvnox Terminal.
//!
//! `window` owns the OS window/event loop and GPU presentation. Terminal state,
//! PTY transport and input encoding stay in `session`, `platform`, `kernel` and
//! `input`; this crate wires them together without knowing VT protocols.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod cli;
pub mod clipboard;
pub mod config;
pub mod effects;
pub mod error;
pub mod fonts_bridge;
pub mod gpu;
pub mod hosts;
pub mod input;
pub mod panes;
pub mod session_bridge;
pub mod ui;
pub mod workspace;

pub use app::{AppOptions, run};
pub use error::WindowError;
