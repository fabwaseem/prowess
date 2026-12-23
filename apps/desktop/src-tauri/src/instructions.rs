// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Files with instructions in the window, such as `AGENTS.md`.

use crate::desk::{Answer, Desk, display, say};
use crate::look::difference;
use crate::view::DiffLine;
use prowess_agents::guide;
use prowess_engine::{Instructed, InstructionChange, InstructionFile, Share, ShareKind};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideFile {
    pub name: String,
    pub path: String,
    #[ts(type = "number")]
    pub bytes: u64,
    /// The same for files that say the same. `null` if it cannot be opened.
    pub same: Option<String>,
    pub readers: Vec<String>,
    /// Agents that would read it, but another file comes first for them.
    pub passed_over: Vec<String>,
    pub too_long_for: Vec<String>,
    /// One of many in a folder. It may be only for certain files.
    pub rule: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuidedAgent {
    pub agent: String,
    pub reads: Vec<String>,
    /// The file that belongs to it.
    pub main: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideChange {
    #[ts(type = "number")]
    pub id: u64,
    /// Seconds since 1970.
    #[ts(type = "number")]
    pub time: u64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Guides {
    pub files: Vec<GuideFile>,
    pub agents: Vec<GuidedAgent>,
    pub changes: Vec<GuideChange>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideText {
    pub name: String,
    pub text: String,
    /// Says which text this is. `null` if there is no such file yet.
    pub seen: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideShare {
    pub agent: String,
    pub file: String,
    /// `refer`, `add` or `copy`.
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuidePlan {
    pub id: u32,
    pub from: String,
    pub shares: Vec<GuideShare>,
    pub fine: Vec<String>,
    /// The agent, and why nothing is done for it.
    pub left: Vec<(String, String)>,
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

impl From<InstructionFile> for GuideFile {
    fn from(file: InstructionFile) -> Self {
        Self {
            path: display(&file.path),
            name: file.name,
            bytes: file.bytes,
            same: file.checksum,
            readers: owned(&file.readers),
            passed_over: owned(&file.passed_over),
            too_long_for: owned(&file.too_long_for),
            rule: file.rule,
        }
    }
}

impl From<Instructed> for GuidedAgent {
    fn from(one: Instructed) -> Self {
        Self {
            agent: one.agent.into(),
            reads: one.reads,
            main: one.main,
            note: one.note.map(String::from),
        }
    }
}

impl From<InstructionChange> for GuideChange {
    fn from(change: InstructionChange) -> Self {
        Self {
            id: change.id,
            time: change.time,
            files: change.files,
        }
    }
}

impl From<&Share> for GuideShare {
    fn from(share: &Share) -> Self {
        Self {
            agent: share.agent.into(),
            file: share.name.clone(),
            kind: match share.kind {
                ShareKind::Refer => "refer",
                ShareKind::Add => "add",
                ShareKind::Copy => "copy",
            }
            .into(),
        }
    }
}

impl Desk {
    pub fn guides(&self) -> Answer<Guides> {
        let context = self.context()?;
        let found = self.engine.instructions(&context);
        let changes = self.engine.instruction_changes(&context).map_err(say)?;
        Ok(Guides {
            files: found.files.into_iter().map(Into::into).collect(),
            agents: found.agents.into_iter().map(Into::into).collect(),
            changes: changes.into_iter().map(Into::into).collect(),
        })
    }

    pub fn guide_text(&self, name: &str) -> Answer<GuideText> {
        let found = self.engine.instruction_text(&self.context()?, name);
        let found = found.map_err(say)?;
        Ok(GuideText {
            name: found.name,
            text: found.text,
            seen: found.checksum,
        })
    }

    pub fn save_guide(
        &self,
        name: &str,
        text: &str,
        seen: Option<&str>,
        also: &[String],
    ) -> Answer<()> {
        self.engine
            .save_instructions(&self.context()?, name, text, seen, also)
            .map_err(say)
    }

    pub fn compare_guides(&self, one: &str, other: &str) -> Answer<Vec<DiffLine>> {
        Ok(difference(
            &self.guide_text(one)?.text,
            &self.guide_text(other)?.text,
        ))
    }

    /// For every agent on this computer that reads such files.
    pub fn plan_guide(&self, name: &str) -> Answer<GuidePlan> {
        let context = self.context()?;
        let mut agents = self.engine.detected_agents();
        agents.retain(|agent| guide(agent.id).is_some());
        let plan = self.engine.plan_share_instructions(&context, name, &agents);
        let plan = plan.map_err(say)?;
        let mut state = self.state();
        state.last_id += 1;
        let left = plan.left.iter();
        let view = GuidePlan {
            id: state.last_id,
            from: plan.from.clone(),
            shares: plan.shares.iter().map(Into::into).collect(),
            fine: owned(&plan.fine),
            left: left.map(|(a, why)| (a.to_string(), why.clone())).collect(),
        };
        state.pending_guide = Some((view.id, plan, context));
        Ok(view)
    }

    pub fn share_guide(&self, id: u32) -> Answer<()> {
        let pending = self
            .state()
            .pending_guide
            .take_if(|(pending, ..)| *pending == id);
        let (_, plan, context) = pending.ok_or("this plan is no longer current; make a new one")?;
        let done = self.engine.share_instructions(&context, &plan);
        done.map_err(say)
    }

    pub fn undo_guide(&self, id: u64) -> Answer<()> {
        self.engine
            .undo_instructions(&self.context()?, id)
            .map_err(say)
    }
}
