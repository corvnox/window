// SPDX-License-Identifier: GPL-3.0-or-later

//! Runtime workspace state for Fase 1 features, wired into AppState.

mod actions;
mod apply;
pub(crate) mod blocks;
mod init;
mod model;
mod restore;

pub(crate) use blocks::preprocess_event;
pub(crate) use model::WorkspaceState;
