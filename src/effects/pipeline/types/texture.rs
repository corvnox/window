// SPDX-License-Identifier: GPL-3.0-or-later

//! Scratch texture names and output selection.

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
