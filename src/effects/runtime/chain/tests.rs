// SPDX-License-Identifier: GPL-3.0-or-later

use super::constants::{SCRATCH_A, SCRATCH_B, SCRATCH_PERSIST};
use super::source::{Source, choose_target};
use crate::effects::pipeline::OutputTexture;

#[test]
fn default_output_ping_pongs_between_a_and_b() {
    assert_eq!(
        choose_target(OutputTexture::Default, Source::Input),
        SCRATCH_A
    );
    assert_eq!(
        choose_target(OutputTexture::Default, Source::Chain(SCRATCH_A)),
        SCRATCH_B
    );
    assert_eq!(
        choose_target(OutputTexture::Default, Source::Chain(SCRATCH_B)),
        SCRATCH_A
    );
    assert_eq!(
        choose_target(OutputTexture::Default, Source::Chain(SCRATCH_PERSIST)),
        SCRATCH_A
    );
}

#[test]
fn fixed_output_textures_are_respected() {
    assert_eq!(
        choose_target(OutputTexture::A, Source::Chain(SCRATCH_B)),
        SCRATCH_A
    );
    assert_eq!(choose_target(OutputTexture::B, Source::Input), SCRATCH_B);
    assert_eq!(
        choose_target(OutputTexture::Persist, Source::Input),
        SCRATCH_PERSIST
    );
}
