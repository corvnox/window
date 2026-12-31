// SPDX-License-Identifier: GPL-3.0-or-later

//! Blur configuration and pass-count clamping.

/// Cheap blur configuration: one or two horizontal+vertical pass pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlurConfig {
    /// Number of separable pairs, clamped to `1..=2`.
    pub passes: u8,
}

impl BlurConfig {
    /// Clamps a raw pass count into the supported `1..=2` range.
    #[must_use]
    pub const fn from_passes(passes: u8) -> Self {
        Self {
            passes: if passes < 1 {
                1
            } else if passes > 2 {
                2
            } else {
                passes
            },
        }
    }
}

impl Default for BlurConfig {
    fn default() -> Self {
        Self { passes: 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_config_clamps_passes_to_one_or_two() {
        assert_eq!(BlurConfig::from_passes(0).passes, 1);
        assert_eq!(BlurConfig::from_passes(1).passes, 1);
        assert_eq!(BlurConfig::from_passes(2).passes, 2);
        assert_eq!(BlurConfig::from_passes(9).passes, 2);
    }
}
