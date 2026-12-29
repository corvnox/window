// SPDX-License-Identifier: GPL-3.0-or-later

//! Effects pipeline stage owned by the GPU presenter.
//!
//! Loads and compiles the configured effect chains lazily from
//! [`EffectsConfig`], rebuilds them when the effects configuration changes and
//! keeps the GPU work off the hot path when effects are disabled or no
//! pipeline is configured.

use crate::config::EffectsConfig;
use crate::effects::{EffectChain, EffectEvent, EffectFrame, EffectOutput, load_effects};

/// Maximum warnings logged for one effects rebuild.
const MAX_LOGGED_WARNINGS: usize = 32;

/// Owns the optional compiled effect chain and its applied configuration.
#[derive(Default)]
pub(crate) struct EffectStage {
    config: EffectsConfig,
    applied: bool,
    size: (u32, u32),
    chain: Option<EffectChain>,
}

impl EffectStage {
    /// Whether the configuration can load any effect chain.
    #[must_use]
    pub(crate) fn config_enabled(config: &EffectsConfig) -> bool {
        config.enabled && !config.shaders.is_empty()
    }

    /// Applies `config`, rebuilding the chain only when the configuration or
    /// the target size changed. Disabled/empty configurations drop the chain
    /// and perform no GPU work.
    pub(crate) fn apply_config(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        config: &EffectsConfig,
    ) {
        let size = (size.0.max(1), size.1.max(1));
        if self.applied && self.config == *config && self.size == size {
            return;
        }
        self.config = config.clone();
        self.applied = true;
        self.size = size;
        self.chain = None;
        if !Self::config_enabled(config) {
            return;
        }
        let loaded = load_effects(config);
        if loaded.is_empty() {
            log_warnings(&loaded.warnings);
            return;
        }
        let mut warnings = loaded.warnings.clone();
        let chain = EffectChain::new_with_step(
            device,
            queue,
            format,
            size.0,
            size.1,
            &loaded,
            config.animation_step_ms,
        );
        warnings.extend(chain.warnings().iter().cloned());
        log_warnings(&warnings);
        self.chain = Some(chain);
    }

    /// Resizes the active chain, if any.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let size = (width.max(1), height.max(1));
        self.size = size;
        if let Some(chain) = self.chain.as_mut() {
            chain.resize(size.0, size.1);
        }
    }

    /// Whether a compiled chain is loaded.
    #[must_use]
    pub(crate) const fn has_effects(&self) -> bool {
        self.chain.is_some()
    }

    /// Whether the active chain has any active animation group.
    #[must_use]
    pub(crate) fn is_active(&self) -> bool {
        self.chain.as_ref().is_some_and(EffectChain::is_active)
    }

    /// Earliest scheduler deadline in chain milliseconds.
    #[must_use]
    pub(crate) fn deadline_ms(&self) -> Option<u64> {
        self.chain.as_ref().and_then(EffectChain::next_deadline_ms)
    }

    /// Forwards an animation event to the active chain.
    pub(crate) fn handle_event(&mut self, now_ms: u64, event: &EffectEvent) {
        if let Some(chain) = self.chain.as_mut() {
            chain.handle_event(now_ms, event);
        }
    }

    /// Runs active groups in `encoder`, or returns `None` when no chain is
    /// loaded.
    pub(crate) fn process<'a>(
        &'a mut self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &'a wgpu::TextureView,
        frame: &EffectFrame,
    ) -> Option<EffectOutput<'a>> {
        self.chain
            .as_mut()
            .map(|chain| chain.process(encoder, scene, frame))
    }
}

fn log_warnings(warnings: &[String]) {
    for warning in warnings.iter().take(MAX_LOGGED_WARNINGS) {
        let line = warning.strip_prefix("effects: ").unwrap_or(warning);
        eprintln!("window: effects: {line}");
    }
    if warnings.len() > MAX_LOGGED_WARNINGS {
        eprintln!(
            "window: effects: {} additional warnings suppressed",
            warnings.len() - MAX_LOGGED_WARNINGS
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_enabled_requires_enabled_flag_and_non_empty_shaders() {
        assert!(!EffectStage::config_enabled(&EffectsConfig::default()));
        assert!(!EffectStage::config_enabled(&EffectsConfig {
            enabled: false,
            shaders: vec!["x-trail".to_owned()],
            ..EffectsConfig::default()
        }));
        assert!(!EffectStage::config_enabled(&EffectsConfig {
            enabled: true,
            shaders: Vec::new(),
            ..EffectsConfig::default()
        }));
        assert!(EffectStage::config_enabled(&EffectsConfig {
            enabled: true,
            shaders: vec!["x-trail".to_owned()],
            ..EffectsConfig::default()
        }));
    }

    #[test]
    fn default_stage_holds_no_chain_or_deadline() {
        let mut stage = EffectStage::default();
        assert!(!stage.has_effects());
        assert!(!stage.is_active());
        assert_eq!(stage.deadline_ms(), None);
        // Resizing without a chain is a no-op.
        stage.resize(320, 200);
        assert!(!stage.has_effects());
    }
}
