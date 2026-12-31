// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::pipeline::{AnimationConfig, Event, Group, OutputTexture, Pipeline};
use crate::effects::vars::VarMap;

pub(super) fn group(animation: AnimationConfig) -> Group {
    Group {
        shaders: vec!["a".to_owned()],
        vars: VarMap::new(),
        animation,
        attach: false,
        output_texture: OutputTexture::Default,
    }
}

pub(super) fn pipeline(groups: Vec<Group>) -> Pipeline {
    Pipeline {
        textures: Pipeline::default_textures(),
        vars: VarMap::new(),
        groups,
    }
}

pub(super) fn anim_with_start(events: Vec<Event>) -> AnimationConfig {
    AnimationConfig {
        start_events: events,
        ..AnimationConfig::default()
    }
}
