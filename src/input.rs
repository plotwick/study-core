//! The inputs of a study, which the user can change.

use std::collections::BTreeMap;

/// The type of an input, for the settings window and for the check of a new value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputKind {
    Number,
    Integer,
    Bool,
    Text,
    /// One of these member names.
    Enum(Vec<String>),
    /// The name of a price function, for example `close`.
    Price,
    /// A member of this constant family, for example `AverageType`.
    Constant(String),
}

/// The value of an input. `Enum`, `Price`, and `Constant` inputs hold a name as `Text`.
#[derive(Debug, Clone, PartialEq)]
pub enum InputValue {
    Number(f64),
    Bool(bool),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputDecl {
    pub name: String,
    pub kind: InputKind,
    pub default: InputValue,
}

/// New values for inputs, by input name. Inputs that are not in the map keep their default.
pub type InputValues = BTreeMap<String, InputValue>;
