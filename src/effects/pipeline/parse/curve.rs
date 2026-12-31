// SPDX-License-Identifier: GPL-3.0-or-later

//! `animation_curve` directive parsing.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::Curve;

use super::parser::Parser;

impl Parser {
    pub(super) fn group_curve(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let curve = Curve::parse(rest).map_err(|message| EffectError::InvalidCurve {
            line: line_no,
            curve: rest.to_owned(),
            message,
        })?;
        let group = self.group_mut(line_no, "animation_curve")?;
        if group.curve.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_curve directive".to_owned(),
            });
        }
        group.curve = Some(curve);
        Ok(())
    }
}
