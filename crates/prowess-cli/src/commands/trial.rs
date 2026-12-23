// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Trying an MCP server.

use super::App;
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, YELLOW, clean, count, paint, severity};
use prowess_engine::{
    CheckedSkill, EngineError, ScopeContext, SkillChange, ToolChange, TrialReport,
};
use prowess_servers::Link;
use serde_json::json;
use similar::{ChangeTag, TextDiff};
use std::time::Duration;

/// Nobody reads more than this of a description in a list.
const SHORT: usize = 100;

impl App<'_> {
    pub fn try_server(
        &self,
        context: &ScopeContext,
        name: &str,
        agent: Option<&str>,
        limit: Duration,
        yes: bool,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let plan = self.engine.plan_trial(context, name, agent, None)?;
        let what = match plan.link {
            Link::Local { .. } => "This runs on your computer, and can do whatever you can do:",
            _ => "This connects to:",
        };
        self.ui.say(what);
        let shown = clean(&plan.link.shown());
        self.ui.say(format!("  {}", paint(BOLD, shown)));
        self.show_signs(&plan.findings);
        self.show_violations(&plan.violations);
        if !plan.unset.is_empty() {
            self.ui
                .warn(format!("{} is not set", plan.unset.join(", ")));
        }
        if plan.is_critical() && !allow_critical {
            return Err(EngineError::Blocked(vec![plan.name.clone()]).into());
        }
        let refused = plan.refused();
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused).into());
        }
        let agreed = self.ui.confirm("Start it?", yes);
        agreed.map_err(|failure| match failure.code {
            "approval-needed" => failure.hint("read what it would start, then add --yes"),
            _ => failure,
        })?;
        self.ui.progress("Waiting for its answer…");
        let report = self.engine.try_server(&plan, allow_critical, limit)?;
        self.show_trial(name, &report);
        let has_skills = report.skills.as_ref().is_some_and(|all| !all.is_empty());
        let rule = plan.blocking_rule().filter(|_| has_skills);
        if let Some(rule) = &rule {
            self.ui.say(format!(
                "To keep Claude Code from using these skills, add {} to `permissions.deny` in its settings.",
                paint(BOLD, rule)
            ));
        }
        let failed = report.trial.trouble.is_some();
        let advice = report.trial.trouble.as_ref().map(|t| t.advice());
        Outcome::with(
            json!({ "plan": plan, "report": report, "works": !failed, "advice": advice, "blocking_rule": rule }),
            if failed { exit::FAILED } else { 0 },
        )
    }

    fn show_trial(&self, name: &str, report: &TrialReport) {
        let trial = &report.trial;
        let name = clean(name);
        match &trial.trouble {
            Some(trouble) => {
                let why = clean(&trouble.to_string());
                let verdict = if trouble.is_waiting() {
                    paint(YELLOW, "Not ready.")
                } else {
                    paint(RED, "Does not work.")
                };
                self.ui.data(format!("{verdict} {name}: {why}."));
                self.ui.data(format!("  {}", trouble.advice()));
                if let Some(said) = &trial.said {
                    self.ui.data(paint(DIM, "  The last it wrote:"));
                    for line in said.lines().rev().take(12).collect::<Vec<_>>().iter().rev() {
                        self.ui.data(format!("    {}", clean(line)));
                    }
                }
            }
            None => {
                let version = trial.version.as_deref().map(clean).unwrap_or_default();
                let protocol = trial.protocol.as_deref().map(clean).unwrap_or_default();
                let about = format!(
                    "{version} MCP {protocol}, {:.1} s",
                    trial.milliseconds as f64 / 1000.0
                );
                self.ui.data(format!(
                    "{} {} {}",
                    paint(GREEN, "Works."),
                    paint(BOLD, name),
                    paint(DIM, about.trim())
                ));
            }
        }
        for note in &trial.notes {
            self.ui.say(format!("  {note}"));
        }
        if !trial.tools.is_empty() {
            let size = format!(
                "(about {} tokens, if the agent loads all of it)",
                trial.size() / 4
            );
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, count(trial.tools.len(), "tool")),
                paint(DIM, size)
            ));
            for tool in &trial.tools {
                let about = short(&tool.description);
                self.ui
                    .data(format!("  {}  {}", clean(&tool.name), paint(DIM, about)));
            }
        }
        for change in &report.changed_tools {
            self.show_change(change);
        }
        for finding in &report.findings {
            self.show_text_sign(finding);
        }
        if let Some(skills) = &report.skills {
            self.ui.data(paint(BOLD, count(skills.len(), "skill")));
            for skill in skills {
                self.show_served(skill);
            }
        }
        if !report.gone.is_empty() {
            let gone = clean(&report.gone.join(", "));
            self.ui.data(format!("  No longer there: {gone}"));
        }
    }

    fn show_change(&self, change: &ToolChange) {
        let what = change.tool.as_deref().map_or_else(
            || "What it tells every agent".to_string(),
            |tool| format!("The tool {}", clean(tool)),
        );
        let (before, now) = match (&change.before, &change.now) {
            (None, _) => {
                return self
                    .ui
                    .data(format!("  {}", paint(CYAN, format!("{what} is new"))));
            }
            (_, None) => return self.ui.data(format!("  {what} is no longer there")),
            (Some(before), Some(now)) => (before, now),
        };
        self.ui.data(paint(
            YELLOW,
            format!("  {what} says something else than at the last test:"),
        ));
        let diff = TextDiff::from_lines(before.as_str(), now.as_str());
        for line in diff.iter_all_changes() {
            let text = clean(line.value().trim_end());
            match line.tag() {
                ChangeTag::Delete => self.ui.data(paint(RED, format!("    - {text}"))),
                ChangeTag::Insert => self.ui.data(paint(GREEN, format!("    + {text}"))),
                ChangeTag::Equal => {}
            }
        }
    }

    fn show_served(&self, checked: &CheckedSkill) {
        let mark = match checked.change {
            SkillChange::First | SkillChange::Same => String::new(),
            SkillChange::New => paint(CYAN, " new since the last time"),
            SkillChange::Changed => paint(YELLOW, " changed since the last time"),
            SkillChange::Unknown => paint(YELLOW, " made anew each time"),
        };
        let skill = &checked.skill;
        let about = paint(DIM, short(&skill.description));
        self.ui
            .data(format!("  {}{mark}  {about}", clean(&skill.name)));
        for problem in &skill.problems {
            self.ui.data(format!("    {}", clean(problem)));
        }
        for finding in &checked.findings {
            self.show_text_sign(finding);
        }
    }

    fn show_text_sign(&self, finding: &prowess_audit::Finding) {
        let line = finding.line.map(|line| format!(":{line}"));
        self.ui.data(format!(
            "    {} {} ({}{}): {}",
            severity(finding.severity),
            finding.title,
            clean(&finding.file),
            line.unwrap_or_default(),
            clean(&finding.evidence)
        ));
    }
}

fn short(text: &str) -> String {
    let line = text.lines().find(|line| !line.trim().is_empty());
    let line = clean(line.unwrap_or_default().trim());
    match line.char_indices().nth(SHORT) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line,
    }
}
