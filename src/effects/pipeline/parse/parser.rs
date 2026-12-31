// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser state and directive dispatch.

use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{Group, TextureName};
use crate::effects::vars::VarMap;

use super::events::EventSlot;
use super::group_builder::GroupBuilder;
use super::tokens::split_head;

#[derive(Default)]
pub(super) struct Parser {
    pub(super) textures: Option<Vec<TextureName>>,
    pub(super) vars: VarMap,
    pub(super) groups: Vec<Group>,
    pub(super) group: Option<GroupBuilder>,
    pub(super) total_vars: usize,
}

impl Parser {
    pub(super) fn parse_line(&mut self, line: &str, line_no: usize) -> Result<(), EffectError> {
        let (directive, rest) = split_head(line);
        match directive {
            "startgroup" => self.start_group(rest, line_no),
            "endgroup" => self.end_group(rest, line_no),
            "textures" => self.top_textures(rest, line_no),
            "var" => self.add_var(rest, line_no),
            "shaders" => self.group_shaders(rest, line_no),
            "animation_start" => {
                self.group_events(rest, line_no, "animation_start", EventSlot::Start)
            }
            "animation_toggle" => {
                self.group_events(rest, line_no, "animation_toggle", EventSlot::Toggle)
            }
            "animation_stop" => self.group_stop(rest, line_no),
            "animation_step" => self.group_step(rest, line_no),
            "animation_curve" => self.group_curve(rest, line_no),
            "animation_duration" => self.group_duration(rest, line_no),
            "animation_reverse" => self.group_reverse(rest, line_no),
            "animation_loops" => self.group_loops(rest, line_no),
            "attach" => self.group_attach(rest, line_no),
            "output_texture" => self.group_output_texture(rest, line_no),
            other => Err(EffectError::UnknownDirective {
                line: line_no,
                directive: other.to_owned(),
            }),
        }
    }
}
