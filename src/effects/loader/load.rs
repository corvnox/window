// SPDX-License-Identifier: GPL-3.0-or-later

//! Pipeline loading loop.

use super::effects_loader::EffectsLoader;
use super::limits::MAX_LOADED_PIPELINES;
use super::loaded_effects::LoadedEffects;
use super::resolved::push_warning;

impl EffectsLoader {
    /// Loads the given pipeline names.
    #[must_use]
    pub fn load(&self, names: &[String]) -> LoadedEffects {
        let mut out = LoadedEffects::default();
        if names.len() > MAX_LOADED_PIPELINES {
            push_warning(
                &mut out.warnings,
                format!(
                    "effects: {} pipelines requested, loading only the first {MAX_LOADED_PIPELINES}",
                    names.len()
                ),
            );
        }
        for name in names.iter().take(MAX_LOADED_PIPELINES) {
            if out.pipelines.iter().any(|pipeline| &pipeline.name == name) {
                push_warning(
                    &mut out.warnings,
                    format!("effects: duplicate pipeline '{name}' ignored"),
                );
                continue;
            }
            if let Some(pipeline) = self.load_one(name, &mut out.warnings) {
                out.pipelines.push(pipeline);
            }
        }
        out
    }
}
