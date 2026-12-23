// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands that agents run by themselves, for the window.

use crate::desk::{Answer, Desk, display};
use crate::look::visible;
use crate::view::FindingView;
use prowess_agents::Scope;
use prowess_engine::AgentHook;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HookView {
    pub agent: String,
    /// The file it stands in, as it is shown.
    pub path: String,
    /// It belongs to the open project, and not to the account.
    pub of_project: bool,
    pub event: String,
    pub what: String,
    pub off: bool,
    /// Scripts that it starts.
    pub scripts: Vec<String>,
    pub findings: Vec<FindingView>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Hooks {
    pub hooks: Vec<HookView>,
    pub unreadable: Vec<String>,
}

fn view(hook: &AgentHook) -> HookView {
    HookView {
        agent: hook.agent.into(),
        path: display(&hook.path),
        of_project: hook.scope == Scope::Project,
        event: visible(&hook.event),
        what: visible(&hook.what),
        off: hook.off,
        scripts: hook.scripts.iter().map(|path| display(path)).collect(),
        findings: hook.findings.iter().map(FindingView::from).collect(),
    }
}

impl Desk {
    /// Those of the account run in a project too.
    pub fn hooks(&self) -> Answer<Hooks> {
        let context = self.context()?;
        let mut lists = vec![self.engine.hooks(&context)];
        if context.scope == Scope::Project {
            lists.push(self.engine.hooks(&self.engine.user()));
        }
        let here = self.engine.detected_agents();
        let is_here = |hook: &&AgentHook| here.iter().any(|agent| agent.id == hook.agent);
        let hooks = lists.iter().flat_map(|list| &list.hooks);
        let unread = lists.iter().flat_map(|list| &list.unreadable);
        Ok(Hooks {
            hooks: hooks.filter(is_here).map(view).collect(),
            unreadable: unread
                .map(|(path, reason)| format!("{}: {reason}", display(path)))
                .collect(),
        })
    }
}
