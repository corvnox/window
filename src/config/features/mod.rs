// SPDX-License-Identifier: GPL-3.0-or-later

//! Feature configuration tables for the Fase 1 desktop host.

mod a11y;
mod blocks;
mod broadcast;
mod copy_mode;
mod cursor;
mod export;
mod gallery;
mod links;
mod motion;
mod notifications;
mod panes;
mod plugins;
mod profiles;
mod quake;
mod restore;
mod search;
mod shell;
mod shortcuts;
mod ssh;
mod tabs;

pub use a11y::A11yConfig;
pub use blocks::BlocksConfig;
pub use broadcast::BroadcastConfig;
pub use copy_mode::CopyModeConfig;
pub use cursor::{CursorConfig, CursorShape, CursorStyle};
pub use export::ExportConfig;
pub use gallery::GalleryConfig;
pub use links::LinksConfig;
pub use motion::MotionConfig;
pub use notifications::NotificationsConfig;
pub use panes::PanesConfig;
pub use plugins::PluginsConfig;
pub use profiles::{ProfileEntryConfig, ProfilesConfig};
pub use quake::QuakeConfig;
pub use restore::RestoreConfig;
pub use search::SearchConfig;
pub use shell::ShellIntegrationConfig;
pub use shortcuts::{
    MAX_SHORTCUT_BINDINGS, MAX_SHORTCUT_CHARS, ShortcutBindingConfig, ShortcutsConfig,
};
pub use ssh::SshPanelConfig;
pub use tabs::TabBehaviorConfig;
