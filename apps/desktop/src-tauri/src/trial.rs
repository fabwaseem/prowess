// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Trying an MCP server from the window: first what would start, then what
//! came of it. Exactly what was shown is what runs.

use crate::desk::{Answer, Desk, display, say};
use crate::look::{difference, visible};
use crate::servers::{is_local, values};
use crate::view::{DiffLine, FindingView};
use prowess_engine::{CheckedSkill, SkillChange, ToolChange, TrialPlan, TrialReport};
use serde::Serialize;
use std::time::Duration;
use ts_rs::TS;

/// Long enough for a package to be downloaded first.
const LIMIT: Duration = Duration::from_secs(60);
/// A common estimate for English text.
const BYTES_PER_TOKEN: usize = 4;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrialPlanView {
    pub id: u32,
    pub name: String,
    pub what: String,
    pub local: bool,
    pub values: Vec<(String, String)>,
    /// Environment variables that it needs and that are not set.
    pub unset: Vec<String>,
    pub findings: Vec<FindingView>,
    /// Rules that forbid it.
    pub refused: Vec<String>,
    /// Needs a second confirmation.
    pub critical: bool,
    /// The setting with which Claude Code ignores its skills.
    pub blocking_rule: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrialView {
    pub works: bool,
    /// It may be fine, and only waits for a key or a sign-in.
    pub waiting: bool,
    pub trouble: Option<String>,
    pub advice: Option<String>,
    pub version: Option<String>,
    pub protocol: Option<String>,
    pub instructions: Option<String>,
    pub tools: Vec<ToolView>,
    /// Roughly what an agent reads if it loads everything.
    pub tokens: u32,
    /// `null` if it does not offer any.
    pub skills: Option<Vec<ServedSkillView>>,
    /// Names of skills that it had before.
    pub gone: Vec<String>,
    /// When it was tried before, in seconds since 1970.
    #[ts(type = "number | null")]
    pub before: Option<u64>,
    pub changed_tools: Vec<ToolChangeView>,
    /// In what it says about itself and its tools.
    pub findings: Vec<FindingView>,
    /// The end of what a program wrote.
    pub said: Option<String>,
    pub notes: Vec<String>,
    pub seconds: f64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToolChangeView {
    /// `null` for what the server says about itself.
    pub tool: Option<String>,
    /// `new`, `gone` or `changed`.
    pub kind: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToolView {
    pub name: String,
    pub description: String,
    pub tokens: u32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServedSkillView {
    pub uri: String,
    pub name: String,
    pub description: String,
    pub files: usize,
    /// `new`, `changed` or `unknown`, if there is something to say.
    pub change: Option<String>,
    pub problems: Vec<String>,
    pub findings: Vec<FindingView>,
    /// `SKILL.md`, to read it.
    pub text: String,
}

fn tokens(bytes: usize) -> u32 {
    u32::try_from(bytes.div_ceil(BYTES_PER_TOKEN)).unwrap_or(u32::MAX)
}

fn changed_tool(change: &ToolChange) -> ToolChangeView {
    let kind = match (&change.before, &change.now) {
        (None, _) => "new",
        (_, None) => "gone",
        _ => "changed",
    };
    let text = |text: &Option<String>| visible(text.as_deref().unwrap_or_default());
    ToolChangeView {
        tool: change.tool.clone(),
        kind: kind.into(),
        lines: difference(&text(&change.before), &text(&change.now)),
    }
}

impl TrialPlanView {
    fn new(id: u32, plan: &TrialPlan) -> Self {
        Self {
            id,
            name: plan.name.clone(),
            what: plan.link.shown(),
            local: is_local(&plan.link),
            values: values(&plan.link),
            unset: plan.unset.clone(),
            findings: plan.findings.iter().map(FindingView::from).collect(),
            refused: plan.refused().iter().map(ToString::to_string).collect(),
            critical: plan.is_critical(),
            blocking_rule: plan.blocking_rule(),
        }
    }
}

impl From<&CheckedSkill> for ServedSkillView {
    fn from(checked: &CheckedSkill) -> Self {
        let skill = &checked.skill;
        let text = skill.files.get(prowess_core::SKILL_FILE);
        let text = text.map(|file| String::from_utf8_lossy(&file.bytes).into_owned());
        let change = match checked.change {
            SkillChange::First | SkillChange::Same => None,
            SkillChange::New => Some("new"),
            SkillChange::Changed => Some("changed"),
            SkillChange::Unknown => Some("unknown"),
        };
        Self {
            uri: skill.uri.clone(),
            name: skill.name.clone(),
            description: skill.description.clone(),
            files: skill.files.len(),
            change: change.map(String::from),
            problems: skill.problems.clone(),
            findings: checked.findings.iter().map(FindingView::from).collect(),
            text: text.unwrap_or_default(),
        }
    }
}

impl From<&TrialReport> for TrialView {
    fn from(report: &TrialReport) -> Self {
        let trial = &report.trial;
        let trouble = trial.trouble.as_ref();
        let skills = report.skills.as_ref();
        Self {
            works: trouble.is_none(),
            waiting: trouble.is_some_and(prowess_servers::Trouble::is_waiting),
            trouble: trouble.map(ToString::to_string),
            advice: trouble.map(|trouble| trouble.advice().into()),
            version: trial.version.clone(),
            protocol: trial.protocol.clone(),
            instructions: trial.instructions.clone(),
            tools: trial
                .tools
                .iter()
                .map(|tool| ToolView {
                    name: tool.name.clone(),
                    description: tool.description.clone(),
                    tokens: tokens(tool.size),
                })
                .collect(),
            tokens: tokens(trial.size()),
            skills: skills.map(|all| all.iter().map(ServedSkillView::from).collect()),
            gone: report.gone.clone(),
            before: report.before,
            changed_tools: report.changed_tools.iter().map(changed_tool).collect(),
            findings: report.findings.iter().map(FindingView::from).collect(),
            said: trial.said.clone(),
            notes: trial.notes.clone(),
            seconds: Duration::from_millis(trial.milliseconds).as_secs_f64(),
        }
    }
}

impl Desk {
    /// What would be started. Starts nothing.
    pub fn plan_trial(&self, name: &str, agent: &str, path: &str) -> Answer<TrialPlanView> {
        let context = self.context()?;
        // The window knows paths only as they are shown.
        let copies = self.engine.servers(&context).servers;
        let mut paths = copies.into_iter().map(|copy| copy.path);
        let path = paths.find(|real| display(real) == path);
        let path = path.ok_or("this server is no longer there")?;
        let plan = self
            .engine
            .plan_trial(&context, name, Some(agent), Some(&path));
        let plan = plan.map_err(say)?;
        let mut state = self.state();
        state.last_id += 1;
        let view = TrialPlanView::new(state.last_id, &plan);
        state.pending_trial = Some((state.last_id, plan));
        Ok(view)
    }

    pub fn try_server(&self, id: u32, allow_critical: bool) -> Answer<TrialView> {
        let mut state = self.state();
        let pending = state.pending_trial.take_if(|(pending, _)| *pending == id);
        // It can take a minute, and the window has other questions meanwhile.
        drop(state);
        let (_, plan) = pending.ok_or("this is no longer what was shown; try it again")?;
        let report = self.engine.try_server(&plan, allow_critical, LIMIT);
        report.map(|report| TrialView::from(&report)).map_err(say)
    }
}
