// SPDX-License-Identifier: GPL-3.0-or-later

//! Change-detected material diagnostics so hints/fallbacks log once.

use super::MaterialState;
use super::policy::describe_material;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MaterialKey {
    requested: corvnox_platform::window_material::WindowMaterial,
    applied: corvnox_platform::window_material::WindowMaterial,
    compositor_blur: bool,
    reduced_transparency: bool,
    fallback_reason: Option<&'static str>,
    hint: Option<&'static str>,
    glass: bool,
}

/// Records the last diagnostic signature and emits a line only on change.
#[derive(Debug, Default)]
pub struct MaterialLog {
    last: Option<MaterialKey>,
}

impl MaterialLog {
    /// Creates an empty log.
    #[must_use]
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// Returns a diagnostic line when the relevant material state changed.
    ///
    /// Default solid states without hints or fallbacks are silent. Repeating
    /// the same resolution and hint never emits a second line.
    pub fn record(&mut self, state: MaterialState) -> Option<String> {
        let line = describe_material(state)?;
        let resolution = state.resolution;
        let key = MaterialKey {
            requested: resolution.requested,
            applied: resolution.applied,
            compositor_blur: resolution.compositor_blur,
            reduced_transparency: resolution.reduced_transparency,
            fallback_reason: resolution.fallback_reason,
            hint: resolution.hint,
            glass: state.glass,
        };
        if self.last == Some(key) {
            return None;
        }
        self.last = Some(key);
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use corvnox_platform::window_material::{MaterialResolution, WindowMaterial};

    use super::*;

    fn state(applied: WindowMaterial, hint: Option<&'static str>, glass: bool) -> MaterialState {
        MaterialState::new(
            MaterialResolution {
                requested: applied,
                applied,
                compositor_blur: applied.requires_compositor_blur(),
                reduced_transparency: false,
                fallback_reason: None,
                hint,
            },
            glass,
        )
    }

    #[test]
    fn record_deduplicates_identical_states_and_logs_changes() {
        let mut log = MaterialLog::new();
        assert_eq!(log.record(MaterialState::default()), None);

        let blur = state(WindowMaterial::Blur, Some("hint"), true);
        assert!(log.record(blur).is_some());
        assert_eq!(log.record(blur), None);

        let glass_off = blur.with_glass(false);
        assert!(log.record(glass_off).is_some());
        assert_eq!(log.record(glass_off), None);
    }
}
