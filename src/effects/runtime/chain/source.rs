// SPDX-License-Identifier: GPL-3.0-or-later

//! Chain input source and target texture choice.

use crate::effects::pipeline::OutputTexture;

use super::constants::{SCRATCH_A, SCRATCH_B, SCRATCH_PERSIST};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Input,
    Chain(usize),
}

pub(super) fn choose_target(output: OutputTexture, source: Source) -> usize {
    match output {
        OutputTexture::Default => match source {
            Source::Chain(SCRATCH_A) => SCRATCH_B,
            Source::Chain(SCRATCH_B) => SCRATCH_A,
            _ => SCRATCH_A,
        },
        OutputTexture::A => SCRATCH_A,
        OutputTexture::B => SCRATCH_B,
        OutputTexture::Persist => SCRATCH_PERSIST,
    }
}
