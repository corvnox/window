// SPDX-License-Identifier: GPL-3.0-or-later

//! `Display` and `Error` implementations for [`EffectError`].

use std::fmt;

use super::kind::EffectError;

impl fmt::Display for EffectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { bytes, max } => {
                write!(f, "pipeline is {bytes} bytes, maximum is {max}")
            }
            Self::LineTooLong { line, bytes, max } => write!(
                f,
                "line {line}: {bytes} bytes exceeds maximum line length {max}"
            ),
            Self::Syntax { line, message } => write!(f, "line {line}: {message}"),
            Self::UnknownDirective { line, directive } => {
                write!(f, "line {line}: unknown directive '{directive}'")
            }
            Self::UnexpectedDirective {
                line,
                directive,
                message,
            } => write!(f, "line {line}: '{directive}': {message}"),
            Self::Limit {
                line,
                what,
                value,
                max,
            } => write!(f, "line {line}: too many {what} ({value}, maximum {max})"),
            Self::InvalidName {
                line,
                name,
                message,
            } => write!(f, "line {line}: invalid name '{name}': {message}"),
            Self::InvalidValue {
                line,
                field,
                message,
            } => write!(f, "line {line}: invalid {field}: {message}"),
            Self::InvalidEvent {
                line,
                event,
                message,
            } => write!(f, "line {line}: invalid event '{event}': {message}"),
            Self::InvalidCurve {
                line,
                curve,
                message,
            } => write!(f, "line {line}: invalid curve '{curve}': {message}"),
            Self::Duplicate { line, what } => write!(f, "line {line}: duplicate {what}"),
            Self::UnterminatedGroup { line } => {
                write!(f, "line {line}: startgroup without matching endgroup")
            }
            Self::UnexpectedEndgroup { line } => {
                write!(f, "line {line}: endgroup without startgroup")
            }
            Self::EmptyPipeline => f.write_str("pipeline has no groups"),
        }
    }
}

impl std::error::Error for EffectError {}
