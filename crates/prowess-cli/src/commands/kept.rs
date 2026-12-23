// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What agents have written down by themselves, and what is left of something
//! that was removed.

use super::App;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, clean, count, paint, path, severity};
use prowess_agents::{KeptKind, find};
use prowess_audit::Finding;
use prowess_engine::{FoundLine, Kept, Place};
use serde_json::json;

fn name_of(agent: &str) -> &str {
    find(agent).map_or(agent, |agent| agent.name)
}

impl App<'_> {
    pub fn memories(&self, global: bool) -> Result<Outcome, Failure> {
        let scopes = self.scopes(global)?;
        let mut kept: Vec<Kept> = scopes.iter().flat_map(|it| self.engine.kept(it)).collect();
        // Within each group the newest stay first.
        kept.sort_by(|a, b| (a.agent, a.kind, &a.of).cmp(&(b.agent, b.kind, &b.of)));
        let mut last = None;
        for one in &kept {
            let group = (one.agent, one.kind, &one.of);
            if last != Some(group) {
                let what = match one.kind {
                    KeptKind::Memory => "remembers",
                    KeptKind::Task => "does later",
                };
                let of = one.of.as_deref().map(clean).unwrap_or_default();
                let title = format!("{} {what}", name_of(one.agent));
                self.ui
                    .data(format!("{} {}", paint(BOLD, title), paint(DIM, of)));
                last = Some(group);
            }
            let place = paint(DIM, clean(&path(&one.path)));
            self.ui.data(format!("  {}  {place}", clean(&one.name)));
            self.show_found(&one.findings);
        }
        if kept.is_empty() {
            self.ui
                .say("No agent has written anything down here, as far as Prowess can see.");
        } else {
            self.ui.say(format!(
                "{}. Agents read them again later, so something wrong in one stays. To forget one, delete the file.",
                count(kept.len(), "file")
            ));
        }
        Outcome::ok(json!({ "kept": kept }))
    }

    pub fn traces(&self, names: &[String]) -> Result<Outcome, Failure> {
        let scopes = self.scopes(false)?;
        let found = self.engine.traces(&scopes, names);
        for one in &found {
            let (what, place) = match &one.place {
                Place::Thing(_) => continue,
                Place::Instructions { instructions } => {
                    ("Instructions".into(), clean(instructions))
                }
                Place::Kept {
                    kept,
                    agent,
                    path: at,
                } => {
                    let what = match kept {
                        KeptKind::Memory => "Memory",
                        KeptKind::Task => "Task",
                    };
                    (format!("{what} of {}", name_of(agent)), clean(&path(at)))
                }
                Place::Hook {
                    hook,
                    agent,
                    path: at,
                } => (
                    format!("Hook of {} at {}", name_of(agent), clean(hook)),
                    clean(&path(at)),
                ),
                Place::StartUp { start_up } => ("Starts by itself".into(), clean(&path(start_up))),
            };
            self.ui
                .data(format!("{} {}", paint(BOLD, what), paint(DIM, place)));
            for FoundLine { line, text, .. } in &one.lines {
                let at = if *line > 0 {
                    paint(DIM, format!("{line}: "))
                } else {
                    String::new()
                };
                self.ui.data(format!("  {at}{}", clean(text)));
            }
            if one.more > 0 {
                self.ui
                    .data(paint(DIM, format!("  and {} more lines", one.more)));
            }
        }
        let risky = self.engine.risky_start_ups();
        for (file, findings) in &risky {
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, "Starts by itself, with danger signs"),
                paint(DIM, clean(&path(file)))
            ));
            self.show_found(findings);
        }
        let names = clean(&names.join(", "));
        if found.is_empty() {
            self.ui.say(format!(
                "Nothing speaks of {names} in memories, tasks, hooks, instructions or what starts by itself. Scheduled tasks of the system and what is in databases were not looked at."
            ));
        } else {
            self.ui.say(
                "Look at each. Prowess does not change them, as it cannot tell what you still need.",
            );
        }
        let risky: Vec<_> = risky
            .iter()
            .map(|(file, findings)| json!({ "path": path(file), "findings": findings }))
            .collect();
        Outcome::ok(json!({ "found": found, "risky_start_ups": risky }))
    }

    fn show_found(&self, findings: &[Finding]) {
        for finding in findings {
            let line = finding.line.map(|line| format!(" (line {line})"));
            self.ui.data(format!(
                "    {} {}{}: {}",
                severity(finding.severity),
                finding.title,
                line.unwrap_or_default(),
                clean(&finding.evidence)
            ));
        }
    }
}
