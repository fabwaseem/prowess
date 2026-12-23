// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Local, static checks for risky content in a skill.
//!
//! Rules match text. They cannot prove intent, and a clean report is not proof
//! of safety. Nothing here executes or transmits anything.

mod rules;
mod scan;

pub use scan::{audit, excerpt};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

impl Confidence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub confidence: Confidence,
    pub title: &'static str,
    pub file: String,
    /// Absent when the finding is about the file as a whole.
    pub line: Option<usize>,
    /// The matching text, shortened, with secrets masked and invisible
    /// characters escaped.
    pub evidence: String,
    pub impact: &'static str,
    pub advice: &'static str,
}

impl Finding {
    /// Identity across versions of a skill, so that moving a line does not
    /// make an old finding look new.
    pub fn key(&self) -> (&'static str, &str, &str) {
        (self.rule, &self.file, &self.evidence)
    }
}
