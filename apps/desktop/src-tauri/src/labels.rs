// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Favourites, tags and notes in the window, and the search inside the files.

use crate::desk::{Answer, Desk, display, say};
use crate::look::visible;
use crate::sets::{MemberView, member, view};
use prowess_engine::{Label, Member, Place};
use serde::{Deserialize, Serialize};
use tauri::State;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LabelView {
    pub thing: MemberView,
    pub favourite: bool,
    pub tags: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundLineView {
    pub file: String,
    pub line: u32,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundView {
    /// `null` for a file with instructions.
    pub thing: Option<MemberView>,
    pub name: String,
    pub lines: Vec<FoundLineView>,
    pub more: u32,
}

fn label_view(thing: Member, label: Label) -> LabelView {
    LabelView {
        thing: view(thing, None),
        favourite: label.favourite,
        tags: label.tags,
        note: label.note,
    }
}

impl From<prowess_engine::FoundLine> for FoundLineView {
    fn from(line: prowess_engine::FoundLine) -> Self {
        Self {
            file: visible(&line.file),
            line: u32::try_from(line.line).unwrap_or(u32::MAX),
            text: visible(&line.text),
        }
    }
}

impl Desk {
    pub fn labels(&self) -> Answer<Vec<LabelView>> {
        let labels = self.engine.labels().map_err(say)?.into_iter();
        Ok(labels
            .map(|(thing, label)| label_view(thing, label))
            .collect())
    }

    pub fn set_label(&self, wanted: LabelView) -> Answer<LabelView> {
        let thing = member(wanted.thing)?;
        let label = Label {
            favourite: wanted.favourite,
            tags: wanted.tags,
            note: wanted.note,
        };
        let kept = self.engine.set_label(thing.clone(), label);
        Ok(label_view(thing, kept.map_err(say)?))
    }

    pub fn search_installed(&self, words: &str) -> Answer<Vec<FoundView>> {
        let context = self.context()?;
        let found = self.engine.search_installed(&context, &[words.into()]);
        let show = |one: prowess_engine::Found| {
            let (thing, name) = match one.place {
                Place::Thing(thing) => (Some(view(thing.clone(), None)), thing.name().into()),
                Place::Instructions { instructions } => (None, instructions),
                // They have a search of their own.
                Place::Kept { path, .. } | Place::Hook { path, .. } => (None, display(&path)),
                Place::StartUp { start_up } => (None, display(&start_up)),
            };
            let lines = one.lines.into_iter().map(FoundLineView::from);
            FoundView {
                thing,
                name,
                lines: lines.collect(),
                more: u32::try_from(one.more).unwrap_or(u32::MAX),
            }
        };
        Ok(found.map_err(say)?.into_iter().map(show).collect())
    }
}

#[tauri::command(async)]
pub fn labels(desk: State<'_, Desk>) -> Answer<Vec<LabelView>> {
    desk.labels()
}

#[tauri::command(async)]
pub fn set_label(desk: State<'_, Desk>, label: LabelView) -> Answer<LabelView> {
    desk.set_label(label)
}

#[tauri::command(async)]
pub fn search_installed(desk: State<'_, Desk>, words: String) -> Answer<Vec<FoundView>> {
    desk.search_installed(&words)
}
