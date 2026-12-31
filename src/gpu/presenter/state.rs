// SPDX-License-Identifier: GPL-3.0-or-later

//! Presenter resource ownership and construction.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use corvnox_types::Rgb8;
use winit::window::Window;

use crate::error::WindowError;

use super::super::compositor::Compositor;
use super::super::material::{MaterialLog, MaterialState};
use super::effects::EffectStage;
use super::present_pass::PresentPass;
use super::surface::{SurfaceState, create};

/// Owns the wgpu surface and presents composited terminal frames.
///
/// Views are rendered into an offscreen premultiplied RGBA scene (cleared with
/// the theme background at `ui.window.opacity`). The global top-level opacity
/// is applied only in the final presentation pass, along with the surface's
/// alpha-mode conversion (premultiplied or straight). The presenter never
/// touches the terminal core and never holds a screen lock during GPU work.
pub struct GpuPresenter {
    pub(super) surface: SurfaceState,
    pub(super) compositor: Compositor,
    pub(super) present_pass: PresentPass,
    pub(super) material: MaterialState,
    pub(super) material_log: MaterialLog,
    pub(super) background: Rgb8,
    pub(super) requested_opacity: f32,
    pub(super) background_opacity: f32,
    pub(super) effective_opacity: f32,
    pub(super) effective_background_opacity: f32,
    pub(super) effects: EffectStage,
    pub(super) effect_frame_index: u64,
    pub(super) device_lost: Arc<AtomicBool>,
}

impl GpuPresenter {
    /// Creates a wgpu surface, compositor and blit pipeline for a winit window.
    pub fn new(
        window: Arc<Window>,
        instance: &wgpu::Instance,
        width: u32,
        height: u32,
    ) -> Result<Self, WindowError> {
        let surface = create(window, instance, width, height)?;
        let device_lost = Arc::new(AtomicBool::new(false));
        let lost_flag = Arc::clone(&device_lost);
        surface
            .device
            .set_device_lost_callback(move |reason, message| {
                lost_flag.store(true, Ordering::Relaxed);
                eprintln!("window: GPU device lost ({reason:?}): {message}");
            });
        let compositor = Compositor::new(&surface.device, &surface.queue);
        let present_pass = PresentPass::new(&surface.device, &surface.queue, surface.config.format);
        let mut presenter = Self {
            surface,
            compositor,
            present_pass,
            material: MaterialState::default(),
            material_log: MaterialLog::new(),
            background: Rgb8::new(0, 0, 0),
            requested_opacity: 1.0,
            background_opacity: 1.0,
            effective_opacity: 1.0,
            effective_background_opacity: 1.0,
            effects: EffectStage::default(),
            effect_frame_index: 0,
            device_lost,
        };
        presenter.recompute_opacities();
        Ok(presenter)
    }

    /// Reconfigures the swapchain for a new window size.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.surface.resize(width, height);
        self.effects
            .resize(self.surface.config.width, self.surface.config.height);
    }
}
