// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What agents have written down by themselves, and what is left of something
//! that was removed, for the window.

use crate::desk::{Answer, Desk, display};
use crate::labels::FoundLineView;
use crate::look::visible;
use crate::view::FindingView;
use prowess_agents::{KeptKind, Scope, find};
use prowess_engine::{Kept, Place, ScopeContext};
use serde::Serialize;
use tauri::State;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeptView {
    pub agent: String,
    /// Something to do later, and not a memory.
    pub is_task: bool,
    /// As it is shown. It is asked for by this.
    pub path: String,
    pub name: String,
    /// What the agent calls the project it is about.
    pub of: Option<String>,
    #[ts(type = "number")]
    pub size: u64,
    /// In seconds since 1970.
    #[ts(type = "number | null")]
    pub changed: Option<u64>,
    pub findings: Vec<FindingView>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceView {
    /// What it is, in words.
    pub what: String,
    pub place: String,
    pub lines: Vec<FoundLineView>,
    pub more: u32,
    pub findings: Vec<FindingView>,
}

fn view(kept: &Kept) -> KeptView {
    KeptView {
        agent: kept.agent.into(),
        is_task: kept.kind == KeptKind::Task,
        path: display(&kept.path),
        name: visible(&kept.name),
        of: kept.of.as_deref().map(visible),
        size: kept.size,
        changed: kept.changed,
        findings: kept.findings.iter().map(FindingView::from).collect(),
    }
}

fn name_of(agent: &str) -> &str {
    find(agent).map_or(agent, |agent| agent.name)
}

impl Desk {
    /// What is in the account counts in a project too.
    pub(crate) fn all_scopes(&self) -> Answer<Vec<ScopeContext>> {
        let context = self.context()?;
        let is_project = context.scope == Scope::Project;
        let account = is_project.then(|| self.engine.user());
        Ok([context].into_iter().chain(account).collect())
    }

    /// The newest first, of the agents that are here.
    pub fn kept(&self) -> Answer<Vec<KeptView>> {
        let here = self.engine.detected_agents();
        let is_here = |kept: &Kept| here.iter().any(|agent| agent.id == kept.agent);
        let scopes = self.all_scopes()?;
        let mut kept: Vec<Kept> = scopes.iter().flat_map(|it| self.engine.kept(it)).collect();
        kept.retain(is_here);
        kept.sort_by_key(|one| std::cmp::Reverse(one.changed));
        Ok(kept.iter().map(view).collect())
    }

    pub fn kept_text(&self, path: &str) -> Answer<String> {
        for context in self.all_scopes()? {
            // The window knows paths only as they are shown.
            let kept = self.engine.kept(&context).into_iter();
            let mut paths = kept.map(|kept| kept.path);
            if let Some(real) = paths.find(|real| display(real) == path) {
                let text = self.engine.kept_text(&context, &real);
                return text.ok_or_else(|| "it is no text, or it is too large".into());
            }
        }
        Err("this file is no longer there".into())
    }

    pub fn traces(&self, names: &str) -> Answer<Vec<TraceView>> {
        let found = self.engine.traces(&self.all_scopes()?, &[names.into()]);
        let mut traces = Vec::new();
        for one in found {
            let (what, place) = match one.place {
                Place::Thing(_) => continue,
                Place::Instructions { instructions } => ("Instructions".into(), instructions),
                Place::Kept { kept, agent, path } => {
                    let what = match kept {
                        KeptKind::Memory => "Memory",
                        KeptKind::Task => "Task",
                    };
                    (format!("{what} of {}", name_of(&agent)), display(&path))
                }
                Place::Hook { hook, agent, path } => (
                    format!("Hook of {} at {}", name_of(&agent), visible(&hook)),
                    display(&path),
                ),
                Place::StartUp { start_up } => ("Starts by itself".into(), display(&start_up)),
            };
            let lines = one.lines.into_iter().map(FoundLineView::from);
            traces.push(TraceView {
                what,
                place,
                lines: lines.collect(),
                more: u32::try_from(one.more).unwrap_or(u32::MAX),
                findings: Vec::new(),
            });
        }
        let risky = self.engine.risky_start_ups();
        traces.extend(risky.into_iter().map(|(path, findings)| TraceView {
            what: "Starts by itself, with danger signs".into(),
            place: display(&path),
            lines: Vec::new(),
            more: 0,
            findings: findings.iter().map(FindingView::from).collect(),
        }));
        Ok(traces)
    }
}

#[tauri::command(async)]
pub fn kept(desk: State<'_, Desk>) -> Answer<Vec<KeptView>> {
    desk.kept()
}

#[tauri::command(async)]
pub fn kept_text(desk: State<'_, Desk>, path: &str) -> Answer<String> {
    desk.kept_text(path)
}

#[tauri::command(async)]
pub fn traces(desk: State<'_, Desk>, names: &str) -> Answer<Vec<TraceView>> {
    desk.traces(names)
}
