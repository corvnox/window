// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu surface presenter: uploads frames through the compositor and presents.

mod effects;
mod present_pass;
mod surface;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use corvnox_types::Rgb8;
use winit::window::Window;

use crate::config::EffectsConfig;
use crate::effects::{EffectEvent, EffectFrame, EffectOutput};
use crate::error::WindowError;

use super::compositor::{Compositor, SceneParams};
use super::material::{
    MaterialLog, MaterialState, effective_background_opacity, effective_global_opacity,
};
use super::scene::{FrameLayer, FrameView, TEXTURE_FORMAT, ViewId, validate_view};
use effects::EffectStage;
use present_pass::PresentPass;
use surface::{SurfaceState, create};

/// Cache key prefix for effect-chain views passed to the present pass.
const EFFECT_VIEW_KEY: u64 = 1 << 63;

/// Owns the wgpu surface and presents composited terminal frames.
///
/// Views are rendered into an offscreen premultiplied RGBA scene (cleared with
/// the theme background at `ui.window.opacity`). The global top-level opacity
/// is applied only in the final presentation pass, along with the surface's
/// alpha-mode conversion (premultiplied or straight). The presenter never
/// touches the terminal core and never holds a screen lock during GPU work.
pub struct GpuPresenter {
    surface: SurfaceState,
    compositor: Compositor,
    present_pass: PresentPass,
    material: MaterialState,
    material_log: MaterialLog,
    background: Rgb8,
    requested_opacity: f32,
    background_opacity: f32,
    effective_opacity: f32,
    effective_background_opacity: f32,
    effects: EffectStage,
    effect_frame_index: u64,
    device_lost: Arc<AtomicBool>,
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

    /// Requests the global window opacity in `0.2..=1.0`.
    ///
    /// When the surface has no transparent alpha mode the effective opacity
    /// stays `1.0` (safe opaque fallback). Changing opacity on a window created
    /// without a transparent hint stays best-effort until restart.
    pub fn set_opacity(&mut self, opacity: f32) {
        self.requested_opacity = if opacity.is_finite() {
            opacity.clamp(0.2, 1.0)
        } else {
            1.0
        };
        self.recompute_opacities();
    }

    /// Requests the background layer opacity (`ui.window.opacity`, `0..=1`).
    pub fn set_background_opacity(&mut self, opacity: f32) {
        self.background_opacity = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.recompute_opacities();
    }

    /// Sets the theme background color used to clear the scene target.
    pub fn set_background_color(&mut self, color: Rgb8) {
        self.background = color;
    }

    /// Applies a resolved platform material and its internal glass toggle.
    ///
    /// Repeated identical states do not log again; hints and fallbacks emit a
    /// single diagnostic line when they change.
    pub fn set_material_state(&mut self, state: MaterialState) {
        let changed = state != self.material;
        self.material = state;
        if let Some(line) = self.material_log.record(state) {
            eprintln!("window: {line}");
        }
        if changed {
            self.recompute_opacities();
        }
    }

    /// Returns the currently applied material state.
    #[must_use]
    pub const fn material_state(&self) -> MaterialState {
        self.material
    }

    /// Enables or disables internal glass blur while keeping the material.
    pub fn set_glass(&mut self, enabled: bool) {
        self.set_material_state(self.material.with_glass(enabled));
    }

    /// Whether internal glass blur is active (requested and surface-capable).
    #[must_use]
    pub const fn glass_enabled(&self) -> bool {
        self.material.glass && self.surface.transparent
    }

    /// Sets the number of separable blur pass pairs (`1..=2`).
    pub fn set_blur_passes(&mut self, passes: u8) {
        self.compositor.set_blur_passes(passes);
    }

    /// Current blur pass count (`1` or `2`).
    #[must_use]
    pub const fn blur_passes(&self) -> u8 {
        self.compositor.blur_passes()
    }

    /// Effective global opacity applied in the presentation pass.
    #[must_use]
    pub const fn effective_opacity(&self) -> f32 {
        self.effective_opacity
    }

    /// Effective background alpha used to clear the scene.
    #[must_use]
    pub const fn effective_background_opacity(&self) -> f32 {
        self.effective_background_opacity
    }

    /// Last requested global opacity before backend fallback.
    #[must_use]
    pub const fn requested_opacity(&self) -> f32 {
        self.requested_opacity
    }

    /// Whether the surface can composite a non-opaque alpha channel.
    #[must_use]
    pub const fn supports_transparency(&self) -> bool {
        self.surface.transparent
    }

    fn recompute_opacities(&mut self) {
        self.effective_opacity = effective_global_opacity(
            self.requested_opacity,
            self.material.resolution,
            self.surface.transparent,
        );
        self.effective_background_opacity = effective_background_opacity(
            self.background_opacity,
            self.material.resolution,
            self.surface.transparent,
        );
        self.present_pass.set_globals(
            &self.surface.queue,
            self.effective_opacity,
            self.surface.premultiply,
        );
    }

    /// Applies an effects configuration, rebuilding the effect chain only on
    /// actual changes.
    pub fn apply_effects_config(&mut self, config: &EffectsConfig) {
        let size = (self.surface.config.width, self.surface.config.height);
        self.effects.apply_config(
            &self.surface.device,
            &self.surface.queue,
            TEXTURE_FORMAT,
            size,
            config,
        );
    }

    /// Whether a compiled effects chain is loaded.
    #[must_use]
    pub fn has_effects(&self) -> bool {
        self.effects.has_effects()
    }

    /// Whether any effect group is currently animating.
    #[must_use]
    pub fn effects_active(&self) -> bool {
        self.effects.is_active()
    }

    /// Earliest effects scheduler deadline in milliseconds.
    #[must_use]
    pub fn effects_deadline_ms(&self) -> Option<u64> {
        self.effects.deadline_ms()
    }

    /// Forwards an animation event to the effects scheduler.
    pub fn effects_event(&mut self, now_ms: u64, event: &EffectEvent) {
        self.effects.handle_event(now_ms, event);
    }

    /// Reconfigures the swapchain for a new window size.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.surface.resize(width, height);
        self.effects
            .resize(self.surface.config.width, self.surface.config.height);
    }

    /// Uploads all visible views, composites the scene and presents it.
    pub fn present_views(&mut self, views: &[FrameView<'_>]) -> Result<(), WindowError> {
        self.present_views_with_frame(views, &EffectFrame::default())
    }

    /// Uploads all visible views, composites the scene, runs active effects
    /// and presents the resulting view.
    pub fn present_views_with_frame(
        &mut self,
        views: &[FrameView<'_>],
        effect_frame: &EffectFrame,
    ) -> Result<(), WindowError> {
        if self.device_lost.load(Ordering::Relaxed) {
            return Err(WindowError::Graphics("GPU device lost".to_owned()));
        }
        for view in views {
            validate_view(view)?;
        }
        let frame = match self.surface.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.reconfigure();
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(WindowError::Graphics("surface validation error".to_owned()));
            }
        };
        let target_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let params = SceneParams {
            width: self.surface.config.width,
            height: self.surface.config.height,
            background: self.background,
            background_alpha: self.effective_background_opacity,
            glass: self.glass_enabled(),
        };
        let mut encoder =
            self.surface
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("window frame"),
                });
        let output = self.compositor.render_scene(
            &self.surface.device,
            &self.surface.queue,
            &mut encoder,
            views,
            &params,
        )?;
        // Post-processing sits between `render_scene` and the final present
        // pass. The scene target is premultiplied linear RGBA; the effects
        // prelude unpremultiplies on sample and premultiplies on write, so the
        // present pass keeps its existing premultiplied/opacity contract.
        match self
            .effects
            .process(&mut encoder, output.view, effect_frame)
        {
            Some(EffectOutput::Chain(view)) => {
                self.effect_frame_index = self.effect_frame_index.wrapping_add(1);
                let cache_key = EFFECT_VIEW_KEY | self.effect_frame_index;
                self.present_pass.present_view(
                    &self.surface.device,
                    &mut encoder,
                    view,
                    cache_key,
                    &target_view,
                )?;
            }
            _ => {
                self.present_pass.present(
                    &self.surface.device,
                    &mut encoder,
                    &output,
                    &target_view,
                )?;
            }
        }
        self.surface.queue.submit(Some(encoder.finish()));
        self.surface.queue.present(frame);
        Ok(())
    }

    /// Uploads one full-window RGB frame and presents it.
    pub fn present(&mut self, pixels: &[Rgb8], width: u32, height: u32) -> Result<(), WindowError> {
        let (window_w, window_h) = (self.surface.config.width, self.surface.config.height);
        let view = FrameView {
            id: ViewId::new(0),
            pixels,
            rgba: None,
            layer: FrameLayer::Content,
            width,
            height,
            x: 0,
            y: 0,
            w: window_w,
            h: window_h,
            dirty: true,
        };
        self.present_views(&[view])
    }
}
