// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Asking a model for its opinion from the window: first what it would read,
//! then what it said. Exactly what was shown is what is sent.

use crate::desk::{Answer, Desk, say};
use crate::look::visible;
use prowess_engine::{Opinion, Question, Topic, Verdict};
use serde::{Deserialize, Serialize};
use tauri::State;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TopicKind {
    Skill,
    Server,
    Plugin,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelView {
    pub id: String,
    pub name: String,
    /// What it reads does not leave this computer.
    pub local: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct QuestionView {
    pub id: u32,
    pub files: Vec<String>,
    /// No text, or too much of it.
    pub left_out: Vec<String>,
    /// In bytes.
    #[ts(type = "number")]
    pub size: usize,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpinionView {
    pub verdict: VerdictView,
    pub summary: String,
    /// A file, and what is suspicious there.
    pub points: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VerdictView {
    Nothing,
    Unsure,
    Suspicious,
}

impl From<Opinion> for OpinionView {
    fn from(opinion: Opinion) -> Self {
        let points = opinion.points.iter();
        Self {
            verdict: match opinion.verdict {
                Verdict::Nothing => VerdictView::Nothing,
                Verdict::Unsure => VerdictView::Unsure,
                Verdict::Suspicious => VerdictView::Suspicious,
            },
            summary: visible(&opinion.summary),
            points: points
                .map(|point| (visible(&point.file), visible(&point.text)))
                .collect(),
        }
    }
}

impl Desk {
    pub fn models(&self) -> Vec<ModelView> {
        let models = self.engine.models().into_iter();
        let view = |model: prowess_engine::Model| ModelView {
            name: visible(&model.name),
            id: model.id,
            local: model.local,
        };
        models.map(view).collect()
    }

    /// Sends nothing.
    pub fn question(
        &self,
        kind: TopicKind,
        name: &str,
        agent: Option<&str>,
        model: &str,
    ) -> Answer<QuestionView> {
        let mut models = self.engine.models().into_iter();
        let model = models.find(|known| known.id == model);
        let model = model.ok_or("this model can no longer be asked")?;
        let context = self.context()?;
        let question = match kind {
            TopicKind::Skill => self.engine.question(Topic::Skill(&context, name), model),
            TopicKind::Server => {
                let plan = self.engine.plan_trial(&context, name, agent, None);
                let plan = plan.map_err(say)?;
                self.engine.question(Topic::Server(name, &plan.link), model)
            }
            TopicKind::Plugin => {
                let plugins = self.engine.plugins(&context).plugins.into_iter();
                let mut fits =
                    plugins.filter(|one| one.id == name && agent.is_none_or(|a| a == one.agent));
                let plugin = fits.next().ok_or("this plugin is no longer there")?;
                self.engine.question(Topic::Plugin(&plugin), model)
            }
        };
        let question: Question = question.map_err(say)?;
        let shown = |names: &[String]| names.iter().map(|name| visible(name)).collect();
        let mut state = self.state();
        state.last_id += 1;
        let view = QuestionView {
            id: state.last_id,
            files: shown(&question.files),
            left_out: shown(&question.left_out),
            size: question.size,
        };
        state.pending_question = Some((state.last_id, question));
        Ok(view)
    }

    pub fn opinion(&self, id: u32) -> Answer<OpinionView> {
        let mut state = self.state();
        let pending = state
            .pending_question
            .take_if(|(pending, _)| *pending == id);
        // It takes a while, and the window has other questions meanwhile.
        drop(state);
        let (_, question) = pending.ok_or("this is no longer what was shown; ask again")?;
        self.engine
            .opinion(&question)
            .map(OpinionView::from)
            .map_err(say)
    }
}

#[tauri::command(async)]
pub fn models(desk: State<'_, Desk>) -> Vec<ModelView> {
    desk.models()
}

#[tauri::command(async)]
pub fn question(
    desk: State<'_, Desk>,
    kind: TopicKind,
    name: &str,
    agent: Option<&str>,
    model: &str,
) -> Answer<QuestionView> {
    desk.question(kind, name, agent, model)
}

#[tauri::command(async)]
pub fn opinion(desk: State<'_, Desk>, id: u32) -> Answer<OpinionView> {
    desk.opinion(id)
}
