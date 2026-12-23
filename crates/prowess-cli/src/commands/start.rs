// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The first look: what is there, what stands out, and what to do next.

use super::App;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, YELLOW, clean, count, paint};
use anstyle::Style;
use prowess_agents::find;
use prowess_audit::Severity;
use prowess_engine::{CheckLevel, PartKind};
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeSet;

/// Something that stands out, the most important first.
#[derive(Serialize)]
struct Step {
    #[serde(skip)]
    style: Style,
    title: String,
    /// The command that shows more or helps.
    command: String,
}

impl Step {
    fn new(style: Style, title: String, command: impl Into<String>) -> Self {
        let command = command.into();
        Self {
            style,
            title,
            command,
        }
    }
}

fn is_serious(severity: Severity) -> bool {
    severity >= Severity::High
}

/// `1 server has`, `2 servers have`
fn have(number: usize, noun: &str) -> String {
    let verb = if number == 1 { "has" } else { "have" };
    format!("{} {verb}", count(number, noun))
}

impl App<'_> {
    /// Of the user's account. Starts nothing and changes nothing.
    pub fn first_look(&self) -> Result<Outcome, Failure> {
        self.ui.progress("Looking at what your agents have…");
        let context = self.scope(true)?;
        let agents = self.engine.detected_agents();
        let mut unread = Vec::new();
        let skills = self.audit_installed(true, &mut unread)?;
        let servers = self.audit_servers(true, &mut unread)?;
        let plugins = self.engine.plugins(&context).plugins;
        let sizes = (
            skills.len(),
            names(servers.iter().map(|s| &s.name)),
            plugins.len(),
        );

        let mut steps = Vec::new();
        let bad =
            |findings: &[prowess_audit::Finding]| findings.iter().any(|f| is_serious(f.severity));
        let risky = skills.iter().filter(|skill| bad(&skill.findings)).count();
        if risky > 0 {
            let title = format!("{} serious danger signs", have(risky, "skill"));
            steps.push(Step::new(RED, title, "prowess audit --global"));
        }
        let risky = servers
            .iter()
            .filter(|server| server.findings.iter().any(|f| is_serious(f.severity)));
        let risky = names(risky.map(|server| &server.name));
        if risky > 0 {
            let title = format!("{} serious danger signs", have(risky, "MCP server"));
            steps.push(Step::new(RED, title, "prowess audit --global"));
        }
        let enabled = plugins
            .into_iter()
            .filter(|plugin| plugin.enabled)
            .collect();
        // Reading all of them takes long, so what the app found out is used.
        let mut engine = self.engine.clone();
        engine.remember_folders();
        let signs = engine.all_plugin_signs(enabled).into_iter();
        let risky: Vec<_> = signs
            .filter(|(_, signs, _)| signs.iter().any(|sign| is_serious(sign.severity)))
            .collect();
        if let Err(error) = engine.save_facts() {
            self.ui
                .warn(format!("the next time takes as long: {error}"));
        }
        if let Some((first, ..)) = risky.first() {
            let title = format!("{} serious danger signs", have(risky.len(), "plugin"));
            let command = format!("prowess plugin show {} --agent {}", first.id, first.agent);
            steps.push(Step::new(RED, title, command));
        }
        let checks = self.engine.doctor(std::slice::from_ref(&context));
        let broken = checks.iter().filter(|c| c.level == CheckLevel::Error);
        steps.extend(broken.map(|c| Step::new(RED, c.message.clone(), "prowess doctor")));
        let costs = self.engine.costs(&context, &agents)?;
        for cost in &costs {
            if cost
                .skill_limit
                .is_some_and(|limit| cost.skill_list > limit)
            {
                let name = find(cost.agent).map_or(cost.agent, |agent| agent.name);
                let title = format!("{name} has more skills than its list has room for");
                let command = format!("prowess context --global --agent {}", cost.agent);
                steps.push(Step::new(YELLOW, title, command));
            }
        }
        let untested = costs.iter().flat_map(|cost| &cost.parts);
        let untested = untested.filter(|p| p.kind == PartKind::Server && p.start.is_none());
        let untested: BTreeSet<&String> = untested.map(|part| &part.name).collect();
        if let Some(first) = untested.first() {
            let title = format!(
                "{} not passed a test yet",
                have(untested.len(), "MCP server")
            );
            let command = format!("prowess server try {first} --global");
            steps.push(Step::new(CYAN, title, command));
        }
        if agents.is_empty() {
            let title = "Install an agent, or choose one that was not found".into();
            steps.insert(0, Step::new(YELLOW, title, "prowess agents"));
        } else if steps.is_empty() {
            let title = "Nothing stands out. See what else there is for your agents".into();
            steps.push(Step::new(GREEN, title, "prowess discover"));
        }

        let found: Vec<&str> = agents.iter().map(|agent| agent.name).collect();
        self.ui.data(match found.as_slice() {
            [] => paint(BOLD, "No agent was found on this computer"),
            some => format!("{} {}", paint(BOLD, "Agents"), some.join(", ")),
        });
        self.ui.data(format!(
            "{} {}, {} and {}",
            paint(BOLD, "They have"),
            count(sizes.0, "skill"),
            count(sizes.1, "MCP server"),
            count(sizes.2, "plugin")
        ));
        self.ui.data("");
        self.ui.data(paint(BOLD, "What to do next"));
        for (at, step) in steps.iter().enumerate() {
            let title = paint(step.style, clean(&step.title));
            self.ui.data(format!("  {}. {title}", at + 1));
            self.ui
                .data(paint(DIM, format!("     {}", clean(&step.command))));
        }
        let ids: Vec<&str> = agents.iter().map(|agent| agent.id).collect();
        Outcome::ok(json!({
            "agents": ids, "skills": sizes.0, "servers": sizes.1, "plugins": sizes.2,
            "next": steps, "unread": unread,
        }))
    }
}

/// How many different ones: agents often share a server.
fn names<'a>(all: impl Iterator<Item = &'a String>) -> usize {
    all.collect::<BTreeSet<_>>().len()
}
