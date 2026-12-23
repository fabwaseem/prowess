// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Writing one's own skills in the window, and trying whether they start.

use crate::desk::{Answer, Desk, display, say};
use crate::look::visible;
use crate::view::{FindingView, Trait};
use prowess_core::IssueLevel;
use prowess_engine::{Case, OwnText, Tried};
use serde::{Deserialize, Serialize};
use tauri::State;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OwnTextView {
    pub path: String,
    pub text: String,
    /// To notice that another program has changed it meanwhile.
    pub seen: String,
    /// The agents have a copy, which has to be updated.
    pub copied: bool,
    pub earlier: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CheckedTextView {
    /// What is wrong, and whether agents may refuse it for that.
    pub issues: Vec<(String, bool)>,
    pub findings: Vec<FindingView>,
    pub quality: Vec<Trait>,
    /// Tokens at the start of every conversation.
    pub start: u32,
    /// Tokens once an agent uses it.
    pub whole: u32,
}

/// A request to try it with.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CaseView {
    pub request: String,
    pub should: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TestPlanView {
    pub id: u32,
    pub questions: u32,
    /// Skills that Claude Code has the choice between.
    pub choice: u32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TriedView {
    pub request: String,
    pub should: bool,
    pub right: bool,
    pub started: bool,
    pub others: Vec<String>,
    pub failed: Option<String>,
}

impl From<OwnText> for OwnTextView {
    fn from(own: OwnText) -> Self {
        Self {
            path: display(&own.path),
            text: own.text,
            seen: own.checksum,
            copied: own.copied,
            earlier: own.earlier,
        }
    }
}

impl From<Tried> for TriedView {
    fn from(one: Tried) -> Self {
        Self {
            right: one.is_right(),
            started: one.started > 0,
            others: one.others.iter().map(|name| visible(name)).collect(),
            failed: one.failed.as_deref().map(visible),
            request: one.case.request,
            should: one.case.should,
        }
    }
}

impl Desk {
    pub fn own_text(&self, name: &str) -> Answer<OwnTextView> {
        let text = self.engine.own_text(&self.context()?, name);
        text.map(Into::into).map_err(say)
    }

    pub fn check_text(&self, name: &str, text: &str) -> Answer<CheckedTextView> {
        let checked = self.engine.check_text(&self.context()?, name, text);
        let checked = checked.map_err(say)?;
        let issue = |issue: &prowess_core::Issue| {
            let is_error = issue.level == IssueLevel::Error;
            (visible(&issue.message), is_error)
        };
        let small = |size: usize| u32::try_from(size).unwrap_or(u32::MAX);
        Ok(CheckedTextView {
            issues: checked.issues.iter().map(issue).collect(),
            findings: checked.findings.iter().map(FindingView::from).collect(),
            quality: checked.quality.into_iter().map(Into::into).collect(),
            start: small(checked.start),
            whole: small(checked.whole),
        })
    }

    pub fn save_text(&self, name: &str, text: &str, seen: &str) -> Answer<OwnTextView> {
        let _changing = self.no_changes();
        let saved = self.engine.save_text(&self.context()?, name, text, seen);
        saved.map(Into::into).map_err(say)
    }

    /// Asks nobody yet.
    pub fn plan_skill_test(
        &self,
        name: &str,
        text: &str,
        cases: Vec<CaseView>,
    ) -> Answer<TestPlanView> {
        let cases = cases.into_iter().map(|case| Case {
            request: case.request,
            should: case.should,
        });
        let context = self.context()?;
        let test = self
            .engine
            .plan_skill_test(&context, name, Some(text), cases.collect(), 1)
            .map_err(say)?;
        let mut state = self.state();
        state.last_id += 1;
        let view = TestPlanView {
            id: state.last_id,
            questions: (test.cases.len() * test.times) as u32,
            choice: test.choice as u32,
        };
        state.pending_test = Some((view.id, test));
        Ok(view)
    }

    pub fn test_skill(&self, id: u32) -> Answer<Vec<TriedView>> {
        let mut state = self.state();
        let pending = state.pending_test.take_if(|(pending, _)| *pending == id);
        // It takes a while, and the window has other questions meanwhile.
        drop(state);
        let (_, test) = pending.ok_or("this is no longer what was shown; ask again")?;
        let tried = self.engine.test_skill(&test).map_err(say)?;
        Ok(tried.into_iter().map(Into::into).collect())
    }
}

#[tauri::command(async)]
pub fn own_text(desk: State<'_, Desk>, name: &str) -> Answer<OwnTextView> {
    desk.own_text(name)
}

#[tauri::command(async)]
pub fn check_text(desk: State<'_, Desk>, name: &str, text: &str) -> Answer<CheckedTextView> {
    desk.check_text(name, text)
}

#[tauri::command(async)]
pub fn save_text(desk: State<'_, Desk>, name: &str, text: &str, seen: &str) -> Answer<OwnTextView> {
    desk.save_text(name, text, seen)
}

#[tauri::command(async)]
pub fn plan_skill_test(
    desk: State<'_, Desk>,
    name: &str,
    text: &str,
    cases: Vec<CaseView>,
) -> Answer<TestPlanView> {
    desk.plan_skill_test(name, text, cases)
}

#[tauri::command(async)]
pub fn test_skill(desk: State<'_, Desk>, id: u32) -> Answer<Vec<TriedView>> {
    desk.test_skill(id)
}
