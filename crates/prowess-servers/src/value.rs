// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use serde::{Serialize, Serializer};
use std::fmt;

/// The value of a variable or header, which may well be a password. It can
/// be written into an agent's file and compared, but it does not print or
/// serialise: both only tell whether it is there, or which variable it names.
///
/// `${NAME}` stands for an environment variable, whatever the agent's own way
/// of writing that is.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Value(String);

impl Value {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// A value that is read from the environment when the server starts.
    pub fn variable(name: &str) -> Self {
        Self(format!("${{{name}}}"))
    }

    /// Only for writing it where the user wants it.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// The environment variables it names.
    pub fn variables(&self) -> Vec<&str> {
        references(&self.0)
    }

    /// Safe to show: `${NAME}`, or that something is set.
    pub fn shown(&self) -> String {
        match self.variables().as_slice() {
            [] if self.0.is_empty() => "empty".into(),
            [] => "set".into(),
            names => names
                .iter()
                .map(|name| format!("${{{name}}}"))
                .collect::<Vec<_>>()
                .join(", "),
        }
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Value({})", self.shown())
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.shown())
    }
}

pub(crate) fn is_variable_name(name: &str) -> bool {
    let first = name.bytes().next();
    first.is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Every NAME in `${NAME}` and `${NAME:-default}`.
pub(crate) fn references(text: &str) -> Vec<&str> {
    text.split("${")
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(inside, _)| inside.split_once(":-").map_or(inside, |(name, _)| name))
        .filter(|name| is_variable_name(name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_never_shows_itself() {
        let secret = Value::new("sk-live-123");
        let shown = format!(
            "{secret:?} {}",
            serde_json::to_string(&secret).expect("a string")
        );
        assert!(!shown.contains("123"), "{shown}");
        let mixed = Value::new("Bearer ${TOKEN}sk-live-123");
        assert_eq!(mixed.shown(), "${TOKEN}");
        assert_eq!(Value::variable("A_1").variables(), ["A_1"]);
        assert_eq!(references("${A:-x} ${1bad} ${open"), ["A"]);
    }
}
