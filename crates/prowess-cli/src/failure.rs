// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use prowess_engine::EngineError;
use prowess_source::SpecError;

/// Exit codes, documented in API.md. They are part of the interface.
pub mod exit {
    pub const FAILED: u8 = 1;
    pub const USAGE: u8 = 2;
    pub const APPROVAL: u8 = 3;
    pub const BLOCKED: u8 = 4;
    pub const DRIFT: u8 = 5;
}

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
    pub exit: u8,
}

/// What a command produced: its JSON `data`, and an exit code that may be
/// non-zero although the command did its job.
#[derive(Debug)]
pub struct Outcome {
    pub data: serde_json::Value,
    pub exit: u8,
}

impl Failure {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            hint: None,
            exit: exit::FAILED,
        }
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Self::new("usage", message).exit(exit::USAGE)
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn exit(mut self, exit: u8) -> Self {
        self.exit = exit;
        self
    }
}

impl From<EngineError> for Failure {
    fn from(error: EngineError) -> Self {
        let exit = match &error {
            EngineError::Blocked(_) | EngineError::NotAllowed(_) => exit::BLOCKED,
            EngineError::ChecksumMismatch { .. } => exit::DRIFT,
            EngineError::ChoiceNeeded { .. }
            | EngineError::Ambiguous { .. }
            | EngineError::Spec(_) => exit::USAGE,
            _ => exit::FAILED,
        };
        Self {
            code: error.code(),
            hint: error.hint(),
            message: error.to_string(),
            exit,
        }
    }
}

impl From<SpecError> for Failure {
    fn from(error: SpecError) -> Self {
        EngineError::from(error).into()
    }
}

impl Outcome {
    pub fn ok(data: impl serde::Serialize) -> Result<Self, Failure> {
        Self::with(data, 0)
    }

    pub fn with(data: impl serde::Serialize, exit: u8) -> Result<Self, Failure> {
        serde_json::to_value(data)
            .map(|data| Self { data, exit })
            .map_err(|error| {
                Failure::new("io", format!("could not create the JSON output: {error}"))
            })
    }
}
