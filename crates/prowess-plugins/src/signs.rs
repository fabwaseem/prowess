// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What to know before trusting a plugin. Hooks and programs are normal in
//! one, but they run without being asked for each time.

use crate::Parts;
use prowess_audit::Severity;
use prowess_core::FileSet;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sign {
    pub severity: Severity,
    pub rule: Cow<'static, str>,
    pub title: String,
    pub place: String,
    pub evidence: String,
    pub advice: String,
}

const MOST: usize = 160;

/// `files` if they are at hand; without them only what the plugin says it has
/// is looked at.
pub fn signs(parts: &Parts, files: Option<&FileSet>) -> Vec<Sign> {
    let mut found = Vec::new();
    let mut add =
        |severity, rule: &'static str, title: &str, place: &str, evidence: &str, advice: &str| {
            let evidence: String = evidence.chars().take(MOST).collect();
            found.push(Sign {
                severity,
                rule: rule.into(),
                title: title.into(),
                place: place.into(),
                evidence,
                advice: advice.into(),
            });
        };
    for hook in &parts.hooks {
        add(
            Severity::Medium,
            "plugin-hook",
            "Runs a command by itself",
            &format!("When: {}", hook.event),
            &hook.what,
            "The agent runs this without asking each time. Read what it does, and turn the plugin off if you do not need it.",
        );
    }
    for code in &parts.code {
        add(
            Severity::Medium,
            "plugin-code",
            "Runs its own code inside the agent",
            code,
            "",
            "This code can do everything that the agent can. Install it only from people you trust.",
        );
    }
    if !parts.programs.is_empty() {
        add(
            Severity::Low,
            "plugin-program",
            "Brings programs that the agent can start",
            "bin",
            &parts.programs.join(", "),
            "A program can have the name of one that you know. Look at what they are.",
        );
    }
    if !parts.connectors.is_empty() {
        add(
            Severity::Info,
            "plugin-connector",
            "Uses services that you connect in your account",
            "",
            &parts.connectors.join(", "),
            "The connection stays in your account when the plugin is removed. Manage it on the agent's website.",
        );
    }
    for server in &parts.servers {
        found.extend(prowess_servers::check(server).into_iter().map(|one| Sign {
            severity: one.severity,
            rule: one.rule.into(),
            title: one.title.into(),
            place: format!("MCP server {}", server.name),
            evidence: String::new(),
            advice: one.advice,
        }));
    }
    if let Some(files) = files {
        found.extend(prowess_audit::audit(files).into_iter().map(|one| Sign {
            severity: one.severity,
            rule: one.rule.into(),
            title: one.title.into(),
            place: match one.line {
                Some(line) => format!("{}:{line}", one.file),
                None => one.file,
            },
            evidence: one.evidence,
            advice: one.advice.into(),
        }));
    }
    found.sort_by_key(|sign| std::cmp::Reverse(sign.severity));
    found
}
