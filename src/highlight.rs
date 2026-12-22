//! The color classes for the text of a script.

use crate::Span;

/// What a part of a script is. The editor has one color for each class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HighlightClass {
    Keyword,
    Number,
    String,
    Comment,
    Function,
    Constant,
    Operator,
    Identifier,
}

/// A part of a script with its class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightSpan {
    pub span: Span,
    pub class: HighlightClass,
}
