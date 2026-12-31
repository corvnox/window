// SPDX-License-Identifier: GPL-3.0-or-later

//! Initial window state construction entry points.

use std::sync::Arc;

use winit::window::Window;

use crate::app::state::AppState;
use crate::app::state::load_skins;
use crate::config::WindowConfig;
use crate::error::WindowError;
use crate::gpu::GpuPresenter;
use crate::session_bridge::SessionBridge;

impl AppState {
    /// Creates state from the initial tab, window, GPU presenter and config.
    ///
    /// Loads built-in plus user custom skins from the default skins directory.
    pub fn new(
        window: Arc<Window>,
        session: SessionBridge,
        gpu: GpuPresenter,
        config: WindowConfig,
        scale: f64,
        smoke: bool,
    ) -> Result<Self, WindowError> {
        let skins = load_skins();
        Self::new_with_registry(window, session, gpu, config, scale, smoke, skins)
    }
}
