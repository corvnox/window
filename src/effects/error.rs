// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed errors for pipeline parsing and variable substitution.

use std::fmt;

/// Failure while parsing a `.pipeline` document or substituting shader vars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectError {
    /// The pipeline source exceeds the maximum allowed byte size.
    TooLarge {
        /// Actual byte length.
        bytes: usize,
        /// Maximum accepted byte length.
        max: usize,
    },
    /// A single pipeline line exceeds the maximum allowed byte length.
    LineTooLong {
        /// 1-based line number.
        line: usize,
        /// Actual byte length.
        bytes: usize,
        /// Maximum accepted byte length.
        max: usize,
    },
    /// Generic syntax problem anchored to a line.
    Syntax {
        /// 1-based line number.
        line: usize,
        /// Human readable explanation.
        message: String,
    },
    /// A directive name is not part of the supported subset.
    UnknownDirective {
        /// 1-based line number.
        line: usize,
        /// Offending directive token.
        directive: String,
    },
    /// A valid directive appeared in the wrong scope or with arguments.
    UnexpectedDirective {
        /// 1-based line number.
        line: usize,
        /// Directive token.
        directive: String,
        /// Short explanation.
        message: String,
    },
    /// A bounded collection exceeded its hard limit.
    Limit {
        /// 1-based line number.
        line: usize,
        /// Name of the bounded collection.
        what: &'static str,
        /// Attempted count.
        value: usize,
        /// Maximum accepted count.
        max: usize,
    },
    /// A shader, variable or event name is not accepted.
    InvalidName {
        /// 1-based line number.
        line: usize,
        /// Offending name.
        name: String,
        /// Short explanation.
        message: &'static str,
    },
    /// A directive value failed validation.
    InvalidValue {
        /// 1-based line number.
        line: usize,
        /// Directive or field name.
        field: &'static str,
        /// Human readable explanation.
        message: String,
    },
    /// An animation event token is not recognised.
    InvalidEvent {
        /// 1-based line number.
        line: usize,
        /// Offending event token.
        event: String,
        /// Human readable explanation.
        message: String,
    },
    /// An animation curve token is not recognised.
    InvalidCurve {
        /// 1-based line number.
        line: usize,
        /// Offending curve token.
        curve: String,
        /// Human readable explanation.
        message: String,
    },
    /// A directive that may only appear once was repeated in the same scope.
    Duplicate {
        /// 1-based line number.
        line: usize,
        /// Duplicated directive or variable name.
        what: String,
    },
    /// A group was opened but never closed.
    UnterminatedGroup {
        /// 1-based line number of `startgroup`.
        line: usize,
    },
    /// `endgroup` appeared outside a group.
    UnexpectedEndgroup {
        /// 1-based line number.
        line: usize,
    },
    /// The pipeline contains no groups.
    EmptyPipeline,
}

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
