// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Counts what the rules find in samples that others have labelled. Reads one
//! JSON object per line, `{"group": "…", "bad": true, "files": {"SKILL.md": "…"}}`,
//! and keeps nothing. See `scripts/measure/measure.mjs`.

use prowess_audit::{Severity, audit};
use prowess_core::{FileSet, Limits};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead;

#[derive(Deserialize)]
struct Sample {
    group: String,
    bad: bool,
    files: BTreeMap<String, String>,
}

#[derive(Default, Serialize)]
struct Count {
    samples: usize,
    /// Samples with a finding of at least this severity.
    high: usize,
    medium: usize,
    any: usize,
}

#[derive(Default, Serialize)]
struct Rule {
    bad: usize,
    harmless: usize,
}

#[derive(Default, Serialize)]
struct Group {
    bad: Count,
    harmless: Count,
}

#[derive(Default, Serialize)]
struct Report {
    groups: BTreeMap<String, Group>,
    /// In how many samples each rule has found something.
    rules: BTreeMap<&'static str, Rule>,
    unread: usize,
}

fn main() {
    let mut report = Report::default();
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("readable input");
        let sample: Sample = serde_json::from_str(&line).expect("a sample on each line");
        let mut files = FileSet::new();
        let read = sample.files.iter().all(|(name, text)| {
            let bytes = text.clone().into_bytes();
            files.insert(name, bytes, false, &Limits::default()).is_ok()
        });
        if !read {
            report.unread += 1;
            continue;
        }
        let findings = audit(&files);
        let group = report.groups.entry(sample.group).or_default();
        let count = if sample.bad {
            &mut group.bad
        } else {
            &mut group.harmless
        };
        let worst = findings.iter().map(|finding| finding.severity).max();
        count.samples += 1;
        count.any += usize::from(worst.is_some());
        count.medium += usize::from(worst >= Some(Severity::Medium));
        count.high += usize::from(worst >= Some(Severity::High));
        let rules: BTreeSet<_> = findings.iter().map(|finding| finding.rule).collect();
        for rule in rules {
            let rule = report.rules.entry(rule).or_default();
            if sample.bad {
                rule.bad += 1;
            } else {
                rule.harmless += 1;
            }
        }
    }
    let text = serde_json::to_string_pretty(&report).expect("can always be written");
    println!("{text}");
}
