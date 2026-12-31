// SPDX-License-Identifier: GPL-3.0-or-later

//! Error variants for pipeline parsing and variable substitution.

/// Failure while parsing a `.pipeline` document or substituting shader vars.
#[derive(Clone, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum EffectError {
    /// The pipeline source exceeds the maximum allowed byte size.
    TooLarge {
        #[doc = "Actual byte length."] bytes: usize,
        #[doc = "Maximum accepted byte length."] max: usize,
    },
    /// A single pipeline line exceeds the maximum allowed byte length.
    LineTooLong {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Actual byte length."] bytes: usize,
        #[doc = "Maximum accepted byte length."] max: usize,
    },
    /// Generic syntax problem anchored to a line.
    Syntax {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Human readable explanation."] message: String,
    },
    /// A directive name is not part of the supported subset.
    UnknownDirective {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Offending directive token."] directive: String,
    },
    /// A valid directive appeared in the wrong scope or with arguments.
    UnexpectedDirective {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Directive token."] directive: String,
        #[doc = "Short explanation."] message: String,
    },
    /// A bounded collection exceeded its hard limit.
    Limit {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Name of the bounded collection."] what: &'static str,
        #[doc = "Attempted count."] value: usize,
        #[doc = "Maximum accepted count."] max: usize,
    },
    /// A shader, variable or event name is not accepted.
    InvalidName {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Offending name."] name: String,
        #[doc = "Short explanation."] message: &'static str,
    },
    /// A directive value failed validation.
    InvalidValue {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Directive or field name."] field: &'static str,
        #[doc = "Human readable explanation."] message: String,
    },
    /// An animation event token is not recognised.
    InvalidEvent {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Offending event token."] event: String,
        #[doc = "Human readable explanation."] message: String,
    },
    /// An animation curve token is not recognised.
    InvalidCurve {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Offending curve token."] curve: String,
        #[doc = "Human readable explanation."] message: String,
    },
    /// A directive that may only appear once was repeated in the same scope.
    Duplicate {
        #[doc = "1-based line number."] line: usize,
        #[doc = "Duplicated directive or variable name."] what: String,
    },
    /// A group was opened but never closed.
    UnterminatedGroup {
        #[doc = "1-based line number of `startgroup`."] line: usize,
    },
    /// `endgroup` appeared outside a group.
    UnexpectedEndgroup {
        #[doc = "1-based line number."] line: usize,
    },
    /// The pipeline contains no groups.
    EmptyPipeline,
}
