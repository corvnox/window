// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed errors for window startup, session and presentation failures.

use std::fmt;

/// Error returned by the desktop host.
#[derive(Debug)]
pub enum WindowError {
    /// Invalid command-line usage.
    Usage(String),
    /// Event loop or window creation failure.
    Winit(String),
    /// Session/PTY failure.
    Session(String),
    /// Renderer failure.
    Render(String),
    /// GPU/surface failure.
    Graphics(String),
    /// Filesystem/process failure.
    Io(String),
    /// Configuration load/parse failure.
    Config(String),
}

impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(f, "usage: {message}"),
            Self::Winit(message) => write!(f, "window: {message}"),
            Self::Session(message) => write!(f, "session: {message}"),
            Self::Render(message) => write!(f, "render: {message}"),
            Self::Graphics(message) => write!(f, "graphics: {message}"),
            Self::Io(message) => write!(f, "io: {message}"),
            Self::Config(message) => write!(f, "config: {message}"),
        }
    }
}

impl std::error::Error for WindowError {}
