// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Audit results as SARIF 2.1.0, the format GitHub code scanning reads.

use prowess_audit::Severity;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Something that was found in a skill or about an MCP server.
pub struct Sign<'a> {
    pub rule: &'a str,
    pub title: &'a str,
    pub impact: &'a str,
    pub advice: &'a str,
    pub severity: Severity,
    /// Relative to the repository and with forward slashes.
    pub file: String,
    pub line: Option<usize>,
}

pub fn report<'a>(results: impl Iterator<Item = Sign<'a>>) -> Value {
    let mut rules = BTreeMap::new();
    let mut found = Vec::new();
    for finding in results {
        rules.entry(finding.rule).or_insert_with(|| {
            json!({
                "id": finding.rule,
                "shortDescription": { "text": finding.title },
                "fullDescription": { "text": finding.impact },
                "help": { "text": finding.advice },
                "properties": { "tags": ["security"], "security-severity": score(finding.severity) },
            })
        });
        let mut place = json!({
            "artifactLocation": { "uri": uri(&finding.file) }
        });
        // GitHub needs a line, also for findings about a whole file.
        place["region"] = json!({ "startLine": finding.line.unwrap_or(1) });
        found.push(json!({
            "ruleId": finding.rule,
            "level": level(finding.severity),
            "message": { "text": format!("{}. {}", finding.title, finding.advice) },
            "locations": [{ "physicalLocation": place }],
        }));
    }
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": {
                "name": "Prowess",
                "version": env!("CARGO_PKG_VERSION"),
                "informationUri": env!("CARGO_PKG_REPOSITORY"),
                "rules": rules.into_values().collect::<Vec<_>>(),
            } },
            "results": found,
        }],
    })
}

fn level(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low | Severity::Info => "note",
    }
}

/// GitHub sorts by this number, and shows it as low to critical.
fn score(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "9.5",
        Severity::High => "8.0",
        Severity::Medium => "5.5",
        Severity::Low => "3.0",
        Severity::Info => "0.0",
    }
}

fn uri(path: &str) -> String {
    let mut uri = String::new();
    for byte in path.trim_start_matches('/').bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) {
            uri.push(byte.into());
        } else {
            uri += &format!("%{byte:02X}");
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    #[test]
    fn paths_become_uris() {
        assert_eq!(super::uri("a b/c%.md"), "a%20b/c%25.md");
    }
}
