// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What everything adds to the context of each agent, for the window.

use crate::desk::{Answer, Desk, known, say};
use prowess_engine::{AgentCost, Part, PartKind};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CostView {
    pub agent: String,
    /// The largest first. Those of unknown size come last.
    pub parts: Vec<PartView>,
    /// Tokens at the start of every conversation.
    pub start: usize,
    /// It can be less than that.
    pub at_most: bool,
    /// Tokens of the list of skills, and how many it may have in a window of
    /// 200,000. `null` if the agent names no limit.
    pub skill_list: usize,
    pub skill_limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartView {
    /// `skill`, `server` or `plugin`.
    pub kind: String,
    pub name: String,
    /// What a plugin is known by.
    pub id: Option<String>,
    /// It is on the pages that are open now, and not only in the account.
    pub here: bool,
    /// `null` if it is not known.
    pub start: Option<usize>,
    /// Tokens if the agent reads all of it.
    pub whole: Option<usize>,
    pub tools: Option<usize>,
    /// Skills, commands and subagents of a plugin.
    pub inside: usize,
    /// Servers of a plugin, which are not counted.
    pub servers: usize,
}

impl Desk {
    /// For these agents. Starts nothing.
    pub fn costs(&self, agents: &[String]) -> Answer<Vec<CostView>> {
        let context = self.context()?;
        let costs = self.engine.costs(&context, &known(agents)?).map_err(say)?;
        let part = |part: Part| PartView {
            // Plugins of the account are listed in a project too.
            here: part.scope == context.scope || part.kind == PartKind::Plugin,
            kind: match part.kind {
                PartKind::Skill => "skill",
                PartKind::Server => "server",
                PartKind::Plugin => "plugin",
            }
            .into(),
            name: part.name,
            id: part.id,
            start: part.start,
            whole: part.whole,
            tools: part.tools,
            inside: part.inside,
            servers: part.servers,
        };
        let cost = |cost: AgentCost| CostView {
            agent: cost.agent.into(),
            parts: cost.parts.into_iter().map(part).collect(),
            start: cost.start,
            at_most: cost.at_most,
            skill_list: cost.skill_list,
            skill_limit: cost.skill_limit,
        };
        Ok(costs.into_iter().map(cost).collect())
    }
}
