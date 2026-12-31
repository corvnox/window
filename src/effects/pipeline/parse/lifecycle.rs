// SPDX-License-Identifier: GPL-3.0-or-later

//! Group lifecycle directives and parser completion.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{MAX_GROUPS, Pipeline};

use super::group_builder::GroupBuilder;
use super::parser::Parser;

impl Parser {
    pub(super) fn start_group(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        if !rest.is_empty() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "startgroup".to_owned(),
                message: "startgroup takes no arguments".to_owned(),
            });
        }
        if self.group.is_some() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "startgroup".to_owned(),
                message: "nested groups are not supported".to_owned(),
            });
        }
        if self.groups.len() >= MAX_GROUPS {
            return Err(EffectError::Limit {
                line: line_no,
                what: "groups",
                value: self.groups.len() + 1,
                max: MAX_GROUPS,
            });
        }
        self.group = Some(GroupBuilder::new(line_no));
        Ok(())
    }

    pub(super) fn end_group(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        if !rest.is_empty() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "endgroup".to_owned(),
                message: "endgroup takes no arguments".to_owned(),
            });
        }
        let builder = self
            .group
            .take()
            .ok_or(EffectError::UnexpectedEndgroup { line: line_no })?;
        let group = builder.finish(line_no, self.groups.len())?;
        self.groups.push(group);
        Ok(())
    }

    pub(super) fn group_mut(
        &mut self,
        line_no: usize,
        directive: &str,
    ) -> Result<&mut GroupBuilder, EffectError> {
        self.group
            .as_mut()
            .ok_or_else(|| EffectError::UnexpectedDirective {
                line: line_no,
                directive: directive.to_owned(),
                message: "directive is only allowed inside startgroup/endgroup".to_owned(),
            })
    }

    pub(super) fn finish(self) -> Result<Pipeline, EffectError> {
        if let Some(group) = self.group {
            return Err(EffectError::UnterminatedGroup {
                line: group.start_line,
            });
        }
        if self.groups.is_empty() {
            return Err(EffectError::EmptyPipeline);
        }
        Ok(Pipeline {
            textures: self.textures.unwrap_or_else(Pipeline::default_textures),
            vars: self.vars,
            groups: self.groups,
        })
    }
}
