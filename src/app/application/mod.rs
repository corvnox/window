// SPDX-License-Identifier: GPL-3.0-or-later

//! Application handler state and event-loop dispatch.

mod cursor;
mod focus;
mod grid;
mod handler;
mod ime;
mod keyboard;
mod lifecycle;
mod mouse;
mod presenter;
mod resume;
mod session;
mod state;
mod wheel;
mod window;
mod workspace_keys;

pub(super) use state::Application;
