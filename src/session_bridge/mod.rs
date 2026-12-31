// SPDX-License-Identifier: GPL-3.0-or-later

//! Direct-mode bridge between the window and a real PTY session.

mod access;
mod input;
mod session;
mod spawn;

pub use session::SessionBridge;
