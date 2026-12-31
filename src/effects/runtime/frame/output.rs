// SPDX-License-Identifier: GPL-3.0-or-later

//! Process output selection.

/// Result of [`crate::effects::EffectChain::process`].
#[derive(Clone, Copy, Debug)]
pub enum EffectOutput<'a> {
    /// No active group rendered; present the original scene texture.
    Input(&'a wgpu::TextureView),
    /// Present the internal offscreen texture produced by the chain.
    Chain(&'a wgpu::TextureView),
}

impl<'a> EffectOutput<'a> {
    /// View to present for this frame.
    #[must_use]
    pub const fn view(&self) -> &'a wgpu::TextureView {
        match self {
            Self::Input(view) | Self::Chain(view) => view,
        }
    }

    /// Whether the view is the untouched scene input.
    #[must_use]
    pub const fn is_input(&self) -> bool {
        matches!(self, Self::Input(_))
    }
}
