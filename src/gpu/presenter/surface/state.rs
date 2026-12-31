// SPDX-License-Identifier: GPL-3.0-or-later

//! Owned surface state and swapchain reconfiguration.

/// Owned wgpu surface plus device/queue and resolved configuration.
pub(crate) struct SurfaceState {
    pub(crate) surface: wgpu::Surface<'static>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(crate) config: wgpu::SurfaceConfiguration,
    pub(crate) transparent: bool,
    pub(crate) premultiply: bool,
}

impl SurfaceState {
    /// Reconfigures the swapchain for a new window size.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if self.config.width == width && self.config.height == height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.reconfigure();
    }

    /// Reconfigures the surface with the current configuration (outdated/lost).
    pub(crate) fn reconfigure(&self) {
        self.surface.configure(&self.device, &self.config);
    }
}
