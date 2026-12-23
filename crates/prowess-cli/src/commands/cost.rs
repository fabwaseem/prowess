// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What everything adds to the context of an agent.

use super::App;
use crate::failure::{Failure, Outcome};
use crate::ui::{BOLD, DIM, YELLOW, clean, count, paint};
use prowess_agents::{Scope, find};
use prowess_engine::{AgentCost, Part, PartKind, ScopeContext};
use serde_json::json;

const SHOWN: usize = 12;

impl App<'_> {
    pub fn context_cost(
        &self,
        context: &ScopeContext,
        agents: &[String],
        all: bool,
    ) -> Result<Outcome, Failure> {
        let chosen = if agents.is_empty() {
            self.engine.detected_agents()
        } else {
            self.choose_agents(agents, context)?
        };
        if chosen.is_empty() {
            self.ui.warn("no agent was found on this computer");
        }
        let costs = self.engine.costs(context, &chosen)?;
        for cost in &costs {
            self.show_cost(cost, context, all);
        }
        if costs.iter().any(|cost| !cost.parts.is_empty()) {
            self.ui.say(
                "Tokens are estimated: 4 characters each. The agent's own instructions and tools, \
                 and files such as CLAUDE.md, are not counted.",
            );
        }
        Outcome::ok(json!({ "agents": costs }))
    }

    fn show_cost(&self, cost: &AgentCost, context: &ScopeContext, all: bool) {
        let name = find(cost.agent).map_or(cost.agent, |agent| agent.name);
        if cost.parts.is_empty() {
            self.ui
                .data(format!("{}  {}", paint(BOLD, name), paint(DIM, "nothing")));
            return;
        }
        let about = if cost.at_most { "at most" } else { "about" };
        let total = format!("{about} {} tokens at the start", grouped(cost.start));
        self.ui.data(format!("{}  {total}", paint(BOLD, name)));
        let known: Vec<&Part> = cost.parts.iter().filter(|p| p.start.is_some()).collect();
        let shown = if all { known.len() } else { SHOWN };
        let mut rows = Vec::new();
        for part in known.iter().take(shown) {
            let start = grouped(part.start.unwrap_or_default());
            let whole = grouped(part.whole.unwrap_or_default());
            rows.push(vec![
                format!("  {start:>7}"),
                paint(DIM, format!("{whole:>7} if all is read")),
                kind(part.kind).into(),
                format!("{}{}", clean(&part.name), details(part, context)),
            ]);
        }
        self.ui.table(&rows);
        let rest = known.get(shown..).unwrap_or_default();
        if !rest.is_empty() {
            let sum: usize = rest.iter().filter_map(|part| part.start).sum();
            let more = format!(
                "  {:>7}  {} more; --all shows them",
                grouped(sum),
                rest.len()
            );
            self.ui.data(paint(DIM, more));
        }
        if let Some(limit) = cost.skill_limit.filter(|limit| cost.skill_list > *limit) {
            self.ui.data(format!(
                "  {} The list of skills has about {} tokens. In a window of 200,000 it may have {}, \
                 so {name} leaves some of it out and can overlook skills. Turn off what you do not need.",
                paint(YELLOW, "Too many skills."),
                grouped(cost.skill_list),
                grouped(limit)
            ));
        }
        let unknown = cost.parts.iter().filter(|part| part.start.is_none());
        let servers: Vec<_> = unknown
            .filter(|part| part.kind == PartKind::Server)
            .map(|part| clean(&part.name))
            .collect();
        if !servers.is_empty() {
            self.ui.data(format!(
                "  Not counted: {}. `prowess server try <name>` asks a server how much it is.",
                servers.join(", ")
            ));
        }
        let inside: usize = cost.parts.iter().map(|part| part.servers).sum();
        if inside > 0 {
            let servers = count(inside, "server");
            self.ui
                .data(format!("  Not counted: {servers} inside plugins."));
        }
        self.ui.data("");
    }
}

fn kind(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Skill => "skill",
        PartKind::Server => "server",
        PartKind::Plugin => "plugin",
    }
}

fn details(part: &Part, context: &ScopeContext) -> String {
    let mut all = Vec::new();
    all.extend(part.tools.map(|tools| count(tools, "tool")));
    if part.inside > 0 {
        all.push(count(part.inside, "part"));
    }
    // Without this, someone looks for it in the project.
    if context.scope == Scope::Project && part.scope == Scope::User {
        all.push("your account".into());
    }
    if all.is_empty() {
        return String::new();
    }
    format!(" ({})", all.join(", "))
}

/// `12,345`
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
