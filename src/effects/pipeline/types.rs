// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed pipeline model: textures, events, animation curves and groups.

use std::fmt;

use crate::effects::vars::VarMap;

/// Maximum groups accepted by a single pipeline.
pub const MAX_GROUPS: usize = 16;
/// Maximum shaders referenced by one group.
pub const MAX_SHADERS_PER_GROUP: usize = 8;
/// Maximum variables in the top-level scope or in one group.
pub const MAX_VARS_PER_SCOPE: usize = 64;
/// Maximum variables across the whole pipeline.
pub const MAX_VARS_TOTAL: usize = 256;
/// Maximum byte length of a `.pipeline` file.
pub const MAX_PIPELINE_BYTES: usize = 256 * 1024;
/// Maximum byte length of a single `.pipeline` line.
pub const MAX_LINE_BYTES: usize = 4096;
/// Maximum events listed in one `animation_start`/`animation_toggle` line.
pub const MAX_EVENTS_PER_DIRECTIVE: usize = 8;
/// Maximum animation timing value in milliseconds (24 hours).
pub const MAX_DURATION_MS: u32 = 86_400_000;
/// Maximum `animation_step` value in milliseconds.
pub const MAX_ANIMATION_STEP_MS: u32 = 1000;
/// Maximum finite loop count (`0` means loop forever).
pub const MAX_LOOPS: u32 = 1000;
/// Maximum steps accepted by `steps(n, ...)`.
pub const MAX_STEP_COUNT: u32 = 1000;

/// Named scratch textures available to a pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextureName {
    /// First ping-pong scratch texture.
    A,
    /// Second ping-pong scratch texture.
    B,
    /// Texture that persists between frames.
    Persist,
}

impl TextureName {
    /// Parses a `textures` token.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "a" => Some(Self::A),
            "b" => Some(Self::B),
            "persist" => Some(Self::Persist),
            _ => None,
        }
    }

    /// Returns the canonical token name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::Persist => "persist",
        }
    }
}

/// Group output texture selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OutputTexture {
    /// Automatic ping-pong between `a` and `b`.
    #[default]
    Default,
    /// Write to texture `a`.
    A,
    /// Write to texture `b`.
    B,
    /// Write to the persistent texture.
    Persist,
}

impl std::str::FromStr for OutputTexture {
    type Err = String;

    fn from_str(token: &str) -> Result<Self, Self::Err> {
        match token {
            "default" => Ok(Self::Default),
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            "persist" => Ok(Self::Persist),
            _ => Err("expected default, a, b or persist".to_owned()),
        }
    }
}

/// Animation trigger event.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    /// The cursor trail moved.
    CursorTrailMove,
    /// The terminal bell rang.
    Bell,
    /// The window gained focus.
    FocusIn,
    /// The window lost focus.
    FocusOut,
    /// User defined event `user:<name>`.
    User(String),
}

/// Maximum length of a `user:<name>` event name.
pub const MAX_USER_EVENT_LEN: usize = 64;

impl Event {
    /// Parses an event token.
    pub fn parse(token: &str) -> Result<Self, String> {
        match token {
            "cursor-trail-move" => Ok(Self::CursorTrailMove),
            "bell" => Ok(Self::Bell),
            "focus-in" => Ok(Self::FocusIn),
            "focus-out" => Ok(Self::FocusOut),
            other => {
                let Some(name) = other.strip_prefix("user:") else {
                    return Err(
                        "expected cursor-trail-move, bell, focus-in, focus-out or user:<name>"
                            .to_owned(),
                    );
                };
                if name.is_empty() {
                    return Err("user event name must not be empty".to_owned());
                }
                if name.chars().count() > MAX_USER_EVENT_LEN {
                    return Err(format!(
                        "user event name exceeds {MAX_USER_EVENT_LEN} characters"
                    ));
                }
                if !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
                {
                    return Err(
                        "user event name accepts only ASCII letters, digits, '_', '-' and '.'"
                            .to_owned(),
                    );
                }
                Ok(Self::User(name.to_owned()))
            }
        }
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CursorTrailMove => f.write_str("cursor-trail-move"),
            Self::Bell => f.write_str("bell"),
            Self::FocusIn => f.write_str("focus-in"),
            Self::FocusOut => f.write_str("focus-out"),
            Self::User(name) => write!(f, "user:{name}"),
        }
    }
}

/// When an active group stops by itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum StopCondition {
    /// Deactivate after the given milliseconds.
    AfterMs(u32),
    /// Deactivate when the given event arrives.
    OnEvent(Event),
    /// Never stop automatically.
    #[default]
    Never,
}

/// Reverse playback configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReverseMode {
    /// Play forward.
    #[default]
    No,
    /// Mirror progress for the whole animation.
    Yes,
    /// Play forward until the given milliseconds, then mirror.
    AfterMs(u32),
}

/// Step easing position for `steps(n, ...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPosition {
    /// Jump at the start of each interval (`start`/`jump-start`).
    JumpStart,
    /// Jump at the end of each interval (`end`/`jump-end`).
    JumpEnd,
}

/// Timing curve applied to normalised animation progress.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Curve {
    /// Identity curve.
    #[default]
    Linear,
    /// CSS `ease` cubic-bezier(0.25, 0.1, 0.25, 1.0).
    Ease,
    /// CSS `ease-in` cubic-bezier(0.42, 0.0, 1.0, 1.0).
    EaseIn,
    /// CSS `ease-out` cubic-bezier(0.0, 0.0, 0.58, 1.0).
    EaseOut,
    /// CSS `ease-in-out` cubic-bezier(0.42, 0.0, 0.58, 1.0).
    EaseInOut,
    /// CSS `step-start` (one jump at the start).
    StepStart,
    /// CSS `step-end` (one jump at the end).
    StepEnd,
    /// Custom cubic Bezier with `x1`/`x2` in `0..=1`.
    CubicBezier {
        /// First control point x.
        x1: f32,
        /// First control point y.
        y1: f32,
        /// Second control point x.
        x2: f32,
        /// Second control point y.
        y2: f32,
    },
    /// Stepped easing with a finite step count.
    Steps {
        /// Number of steps (`1..=MAX_STEP_COUNT`).
        count: u32,
        /// Step jump position.
        position: StepPosition,
    },
}

/// Per-group animation directives.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationConfig {
    /// Events that start (or restart) the group.
    pub start_events: Vec<Event>,
    /// Automatic stop condition.
    pub stop: StopCondition,
    /// Override for the scheduler frame step in milliseconds.
    pub step_ms: Option<u32>,
    /// Easing curve applied to progress.
    pub curve: Curve,
    /// Events that toggle the group on/off.
    pub toggle_events: Vec<Event>,
    /// Explicit duration in milliseconds.
    pub duration_ms: Option<u32>,
    /// Reverse playback mode.
    pub reverse: ReverseMode,
    /// Number of loops; `0` means loop forever.
    pub loops: u32,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            start_events: Vec::new(),
            stop: StopCondition::Never,
            step_ms: None,
            curve: Curve::Linear,
            toggle_events: Vec::new(),
            duration_ms: None,
            reverse: ReverseMode::No,
            loops: 1,
        }
    }
}

/// A shader group inside a pipeline.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Shader names executed in order.
    pub shaders: Vec<String>,
    /// Group-scoped variables overriding top-level variables.
    pub vars: VarMap,
    /// Animation directives for the group.
    pub animation: AnimationConfig,
    /// Mirror the previous group's active state.
    pub attach: bool,
    /// Output texture selection.
    pub output_texture: OutputTexture,
}

/// Parsed `.pipeline` document.
#[derive(Clone, Debug, PartialEq)]
pub struct Pipeline {
    /// Declared scratch textures (metadata; the runtime always allocates all).
    pub textures: Vec<TextureName>,
    /// Top-level variables.
    pub vars: VarMap,
    /// Ordered shader groups.
    pub groups: Vec<Group>,
}

impl Pipeline {
    /// Returns the default top-level textures when `textures` is omitted.
    #[must_use]
    pub fn default_textures() -> Vec<TextureName> {
        vec![TextureName::A, TextureName::B, TextureName::Persist]
    }

    /// Effective variables for a group (top-level overridden by group vars).
    #[must_use]
    pub fn effective_vars(&self, group_index: usize) -> VarMap {
        let mut vars = self.vars.clone();
        if let Some(group) = self.groups.get(group_index) {
            for (name, value) in group.vars.iter() {
                vars.insert(name.to_owned(), value.clone());
            }
        }
        vars
    }

    /// All unique shader names referenced by any group, in first-use order.
    #[must_use]
    pub fn shader_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for group in &self.groups {
            for shader in &group.shaders {
                if !names.contains(shader) {
                    names.push(shader.clone());
                }
            }
        }
        names
    }
}
