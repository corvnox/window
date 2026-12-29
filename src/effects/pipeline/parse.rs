// SPDX-License-Identifier: GPL-3.0-or-later

//! Line-oriented `.pipeline` parser with bounded collections and typed errors.

use crate::config::is_valid_shader_name;
use crate::effects::error::EffectError;
use crate::effects::pipeline::types::{
    AnimationConfig, Curve, Event, Group, MAX_DURATION_MS, MAX_EVENTS_PER_DIRECTIVE, MAX_GROUPS,
    MAX_LINE_BYTES, MAX_LOOPS, MAX_PIPELINE_BYTES, MAX_SHADERS_PER_GROUP, MAX_VARS_PER_SCOPE,
    MAX_VARS_TOTAL, OutputTexture, Pipeline, ReverseMode, StopCondition, TextureName,
};
use crate::effects::pipeline::types::{MAX_ANIMATION_STEP_MS, MAX_USER_EVENT_LEN};
use crate::effects::vars::{VarMap, VarType, parse_var_value};

/// Parses a `.pipeline` document.
pub fn parse_pipeline(text: &str) -> Result<Pipeline, EffectError> {
    if text.len() > MAX_PIPELINE_BYTES {
        return Err(EffectError::TooLarge {
            bytes: text.len(),
            max: MAX_PIPELINE_BYTES,
        });
    }
    let mut parser = Parser::default();
    for (index, raw_line) in text.lines().enumerate() {
        let line_no = index + 1;
        if raw_line.len() > MAX_LINE_BYTES {
            return Err(EffectError::LineTooLong {
                line: line_no,
                bytes: raw_line.len(),
                max: MAX_LINE_BYTES,
            });
        }
        let without_comment = match raw_line.find('#') {
            Some(pos) => &raw_line[..pos],
            None => raw_line,
        };
        let line = without_comment.trim();
        if line.is_empty() {
            continue;
        }
        parser.parse_line(line, line_no)?;
    }
    parser.finish()
}

#[derive(Default)]
struct GroupBuilder {
    start_line: usize,
    shaders: Option<Vec<String>>,
    vars: VarMap,
    start_events: Option<Vec<Event>>,
    stop: Option<StopCondition>,
    step_ms: Option<u32>,
    curve: Option<Curve>,
    toggle_events: Option<Vec<Event>>,
    duration_ms: Option<u32>,
    reverse: Option<ReverseMode>,
    loops: Option<u32>,
    attach_line: Option<usize>,
    attach_seen: bool,
    output_texture: Option<OutputTexture>,
}

impl GroupBuilder {
    fn new(start_line: usize) -> Self {
        Self {
            start_line,
            ..Self::default()
        }
    }

    fn finish(self, line_no: usize, groups_before: usize) -> Result<Group, EffectError> {
        let shaders = self.shaders.ok_or_else(|| EffectError::Syntax {
            line: line_no,
            message: "group requires a shaders directive".to_owned(),
        })?;
        if shaders.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "shaders directive must list at least one shader".to_owned(),
            });
        }
        if let Some(attach_line) = self.attach_line
            && groups_before == 0
        {
            return Err(EffectError::InvalidValue {
                line: attach_line,
                field: "attach",
                message: "the first group cannot attach to a previous group".to_owned(),
            });
        }
        Ok(Group {
            shaders,
            vars: self.vars,
            animation: AnimationConfig {
                start_events: self.start_events.unwrap_or_default(),
                stop: self.stop.unwrap_or_default(),
                step_ms: self.step_ms,
                curve: self.curve.unwrap_or_default(),
                toggle_events: self.toggle_events.unwrap_or_default(),
                duration_ms: self.duration_ms,
                reverse: self.reverse.unwrap_or_default(),
                loops: self.loops.unwrap_or(1),
            },
            attach: self.attach_seen,
            output_texture: self.output_texture.unwrap_or_default(),
        })
    }
}

#[derive(Default)]
struct Parser {
    textures: Option<Vec<TextureName>>,
    vars: VarMap,
    groups: Vec<Group>,
    group: Option<GroupBuilder>,
    total_vars: usize,
}

impl Parser {
    fn parse_line(&mut self, line: &str, line_no: usize) -> Result<(), EffectError> {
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

    fn start_group(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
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

    fn end_group(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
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

    fn top_textures(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        if self.group.is_some() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "textures".to_owned(),
                message: "textures is only allowed at top level".to_owned(),
            });
        }
        if self.textures.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "textures directive".to_owned(),
            });
        }
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.is_empty() {
            return Err(EffectError::InvalidValue {
                line: line_no,
                field: "textures",
                message: "expected at least one of a, b, persist".to_owned(),
            });
        }
        if tokens.len() > 3 {
            return Err(EffectError::Limit {
                line: line_no,
                what: "textures",
                value: tokens.len(),
                max: 3,
            });
        }
        let mut textures = Vec::with_capacity(tokens.len());
        for token in tokens {
            let texture = TextureName::parse(token).ok_or_else(|| EffectError::InvalidValue {
                line: line_no,
                field: "textures",
                message: format!("expected a, b or persist, got '{token}'"),
            })?;
            if textures.contains(&texture) {
                return Err(EffectError::InvalidValue {
                    line: line_no,
                    field: "textures",
                    message: format!("duplicate texture '{token}'"),
                });
            }
            textures.push(texture);
        }
        self.textures = Some(textures);
        Ok(())
    }

    fn add_var(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let (type_token, after_type) = split_head(rest);
        if type_token.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "var expects: var <type> <name> <value>".to_owned(),
            });
        }
        let var_type = VarType::parse(type_token).ok_or_else(|| EffectError::InvalidValue {
            line: line_no,
            field: "var type",
            message: format!(
                "expected float, int, uint, bool, float2, float3, float4, vec2, vec3 or vec4, got '{type_token}'"
            ),
        })?;
        let (name, value) = split_head(after_type);
        if name.is_empty() || value.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "var expects: var <type> <name> <value>".to_owned(),
            });
        }
        validate_var_name(name, line_no)?;
        let parsed =
            parse_var_value(var_type, value).map_err(|message| EffectError::InvalidValue {
                line: line_no,
                field: "var value",
                message: format!("'{name}': {message}"),
            })?;
        let scope_len = match &self.group {
            Some(group) => group.vars.len(),
            None => self.vars.len(),
        };
        if scope_len >= MAX_VARS_PER_SCOPE {
            return Err(EffectError::Limit {
                line: line_no,
                what: "vars in scope",
                value: scope_len + 1,
                max: MAX_VARS_PER_SCOPE,
            });
        }
        if self.total_vars >= MAX_VARS_TOTAL {
            return Err(EffectError::Limit {
                line: line_no,
                what: "vars in pipeline",
                value: self.total_vars + 1,
                max: MAX_VARS_TOTAL,
            });
        }
        let target = if let Some(group) = &mut self.group {
            &mut group.vars
        } else {
            &mut self.vars
        };
        if target.get(name).is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: format!("var '{name}'"),
            });
        }
        target.insert(name.to_owned(), parsed);
        self.total_vars += 1;
        Ok(())
    }

    fn group_mut(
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

    fn group_shaders(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let group = self.group_mut(line_no, "shaders")?;
        if group.shaders.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "shaders directive".to_owned(),
            });
        }
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        if tokens.is_empty() {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "shaders expects at least one shader name".to_owned(),
            });
        }
        if tokens.len() > MAX_SHADERS_PER_GROUP {
            return Err(EffectError::Limit {
                line: line_no,
                what: "shaders per group",
                value: tokens.len(),
                max: MAX_SHADERS_PER_GROUP,
            });
        }
        let mut shaders = Vec::with_capacity(tokens.len());
        for token in tokens {
            if !is_valid_shader_name(token) {
                return Err(EffectError::InvalidName {
                    line: line_no,
                    name: token.to_owned(),
                    message: "shader names are single tokens of ASCII letters, digits, '.', '_' or '-' (max 64 chars)",
                });
            }
            shaders.push(token.to_owned());
        }
        group.shaders = Some(shaders);
        Ok(())
    }

    fn group_events(
        &mut self,
        rest: &str,
        line_no: usize,
        directive: &str,
        slot: EventSlot,
    ) -> Result<(), EffectError> {
        let events = parse_events(rest, line_no)?;
        let group = self.group_mut(line_no, directive)?;
        let target = match slot {
            EventSlot::Start => &mut group.start_events,
            EventSlot::Toggle => &mut group.toggle_events,
        };
        if target.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: format!("{directive} directive"),
            });
        }
        *target = Some(events);
        Ok(())
    }

    fn group_stop(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let token = rest.trim();
        if token.is_empty() || token.split_whitespace().count() != 1 {
            return Err(EffectError::Syntax {
                line: line_no,
                message: "animation_stop expects one of: <ms>, <event> or never".to_owned(),
            });
        }
        let stop = if token == "never" {
            StopCondition::Never
        } else if let Ok(ms) = token.parse::<u32>() {
            StopCondition::AfterMs(parse_ms(ms, line_no, "animation_stop", MAX_DURATION_MS)?)
        } else {
            let event = Event::parse(token).map_err(|message| EffectError::InvalidEvent {
                line: line_no,
                event: token.to_owned(),
                message,
            })?;
            StopCondition::OnEvent(event)
        };
        let group = self.group_mut(line_no, "animation_stop")?;
        if group.stop.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_stop directive".to_owned(),
            });
        }
        group.stop = Some(stop);
        Ok(())
    }

    fn group_step(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let ms = parse_single_u32(rest, line_no, "animation_step")?;
        let ms = parse_ms_nonzero(ms, line_no, "animation_step", MAX_ANIMATION_STEP_MS)?;
        let group = self.group_mut(line_no, "animation_step")?;
        if group.step_ms.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_step directive".to_owned(),
            });
        }
        group.step_ms = Some(ms);
        Ok(())
    }

    fn group_curve(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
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

    fn group_duration(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let ms = parse_single_u32(rest, line_no, "animation_duration")?;
        let ms = parse_ms_nonzero(ms, line_no, "animation_duration", MAX_DURATION_MS)?;
        let group = self.group_mut(line_no, "animation_duration")?;
        if group.duration_ms.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_duration directive".to_owned(),
            });
        }
        group.duration_ms = Some(ms);
        Ok(())
    }

    fn group_reverse(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let token = rest.trim();
        let reverse = match token {
            "yes" => ReverseMode::Yes,
            "no" => ReverseMode::No,
            "" => {
                return Err(EffectError::Syntax {
                    line: line_no,
                    message: "animation_reverse expects yes, no or <ms>".to_owned(),
                });
            }
            other => {
                let ms = other
                    .parse::<u32>()
                    .map_err(|_| EffectError::InvalidValue {
                        line: line_no,
                        field: "animation_reverse",
                        message: format!("expected yes, no or <ms>, got '{other}'"),
                    })?;
                ReverseMode::AfterMs(parse_ms(ms, line_no, "animation_reverse", MAX_DURATION_MS)?)
            }
        };
        let group = self.group_mut(line_no, "animation_reverse")?;
        if group.reverse.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_reverse directive".to_owned(),
            });
        }
        group.reverse = Some(reverse);
        Ok(())
    }

    fn group_loops(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let loops = parse_single_u32(rest, line_no, "animation_loops")?;
        if loops > MAX_LOOPS {
            return Err(EffectError::InvalidValue {
                line: line_no,
                field: "animation_loops",
                message: format!("expected 0..={MAX_LOOPS}, got {loops}"),
            });
        }
        let group = self.group_mut(line_no, "animation_loops")?;
        if group.loops.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "animation_loops directive".to_owned(),
            });
        }
        group.loops = Some(loops);
        Ok(())
    }

    fn group_attach(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        if !rest.is_empty() {
            return Err(EffectError::UnexpectedDirective {
                line: line_no,
                directive: "attach".to_owned(),
                message: "attach takes no arguments".to_owned(),
            });
        }
        let group = self.group_mut(line_no, "attach")?;
        if group.attach_seen {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "attach directive".to_owned(),
            });
        }
        group.attach_seen = true;
        group.attach_line = Some(line_no);
        Ok(())
    }

    fn group_output_texture(&mut self, rest: &str, line_no: usize) -> Result<(), EffectError> {
        let token = parse_single_token(rest, line_no, "output_texture")?;
        let texture =
            token
                .parse::<OutputTexture>()
                .map_err(|message| EffectError::InvalidValue {
                    line: line_no,
                    field: "output_texture",
                    message,
                })?;
        let group = self.group_mut(line_no, "output_texture")?;
        if group.output_texture.is_some() {
            return Err(EffectError::Duplicate {
                line: line_no,
                what: "output_texture directive".to_owned(),
            });
        }
        group.output_texture = Some(texture);
        Ok(())
    }

    fn finish(self) -> Result<Pipeline, EffectError> {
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

enum EventSlot {
    Start,
    Toggle,
}

fn split_head(line: &str) -> (&str, &str) {
    match line.find(char::is_whitespace) {
        Some(pos) => (&line[..pos], line[pos..].trim()),
        None => (line, ""),
    }
}

fn validate_var_name(name: &str, line_no: usize) -> Result<(), EffectError> {
    let bytes = name.as_bytes();
    let valid_first = bytes
        .first()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_');
    let valid_rest = bytes
        .iter()
        .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
    if !valid_first || !valid_rest || name.len() > 64 {
        return Err(EffectError::InvalidName {
            line: line_no,
            name: name.to_owned(),
            message: "variable names must be WGSL identifiers (ASCII letters, digits, '_', max 64 chars)",
        });
    }
    Ok(())
}

fn parse_events(rest: &str, line_no: usize) -> Result<Vec<Event>, EffectError> {
    let trimmed = rest.trim();
    if trimmed.is_empty() {
        return Err(EffectError::Syntax {
            line: line_no,
            message: "expected one or more events separated by '|'".to_owned(),
        });
    }
    let tokens: Vec<&str> = trimmed.split('|').collect();
    if tokens.len() > MAX_EVENTS_PER_DIRECTIVE {
        return Err(EffectError::Limit {
            line: line_no,
            what: "events per directive",
            value: tokens.len(),
            max: MAX_EVENTS_PER_DIRECTIVE,
        });
    }
    let mut events = Vec::with_capacity(tokens.len());
    for token in tokens {
        let token = token.trim();
        if token.is_empty() {
            return Err(EffectError::InvalidEvent {
                line: line_no,
                event: String::new(),
                message: "empty event in '|' separated list".to_owned(),
            });
        }
        if token.len() > MAX_USER_EVENT_LEN + 5 {
            return Err(EffectError::InvalidEvent {
                line: line_no,
                event: token.chars().take(32).collect(),
                message: "event token is too long".to_owned(),
            });
        }
        let event = Event::parse(token).map_err(|message| EffectError::InvalidEvent {
            line: line_no,
            event: token.to_owned(),
            message,
        })?;
        events.push(event);
    }
    Ok(events)
}

fn parse_single_token<'a>(
    rest: &'a str,
    line_no: usize,
    field: &'static str,
) -> Result<&'a str, EffectError> {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() != 1 {
        return Err(EffectError::Syntax {
            line: line_no,
            message: format!("{field} expects exactly one argument"),
        });
    }
    Ok(tokens[0])
}

fn parse_single_u32(rest: &str, line_no: usize, field: &'static str) -> Result<u32, EffectError> {
    let token = parse_single_token(rest, line_no, field)?;
    token.parse::<u32>().map_err(|_| EffectError::InvalidValue {
        line: line_no,
        field,
        message: format!("expected a non-negative integer, got '{token}'"),
    })
}

fn parse_ms(value: u32, line_no: usize, field: &'static str, max: u32) -> Result<u32, EffectError> {
    if value > max {
        return Err(EffectError::InvalidValue {
            line: line_no,
            field,
            message: format!("expected 0..={max} ms, got {value}"),
        });
    }
    Ok(value)
}

fn parse_ms_nonzero(
    value: u32,
    line_no: usize,
    field: &'static str,
    max: u32,
) -> Result<u32, EffectError> {
    if value == 0 || value > max {
        return Err(EffectError::InvalidValue {
            line: line_no,
            field,
            message: format!("expected 1..={max} ms, got {value}"),
        });
    }
    Ok(value)
}
