// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Sets in the window: what is in them, and turning them on and off.

use crate::desk::{Answer, Desk, say};
use crate::look::visible;
use prowess_engine::{Member, SetChange, Switched};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemberView {
    /// `skill`, `server` or `plugin`.
    pub kind: String,
    pub name: String,
    /// For a plugin, whose it is.
    pub agent: Option<String>,
    /// `null` if it is not installed here any more.
    pub on: Option<bool>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetView {
    pub name: String,
    /// `null` if only a part is on, or nothing of it is installed.
    pub on: Option<bool>,
    pub members: Vec<MemberView>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Sets {
    pub sets: Vec<SetView>,
    /// What can be put into one.
    pub choices: Vec<MemberView>,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SetSwitch {
    On,
    Off,
    Only,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetPlanView {
    pub id: u32,
    pub name: String,
    /// First what goes off, then what goes on.
    pub changes: Vec<MemberView>,
    /// What stays as it is although it should not, and why.
    pub left: Vec<String>,
    /// Skills with critical findings that would be turned on.
    pub critical: Vec<String>,
    /// Rules that forbid it.
    pub refused: Vec<String>,
}

pub(crate) fn view(member: Member, on: Option<bool>) -> MemberView {
    let (kind, name, agent) = match member {
        Member::Skill { name } => ("skill", name, None),
        Member::Server { name } => ("server", name, None),
        Member::Plugin { name, agent } => ("plugin", name, Some(agent)),
    };
    MemberView {
        kind: kind.into(),
        name,
        agent,
        on,
    }
}

pub(crate) fn member(view: MemberView) -> Answer<Member> {
    let MemberView {
        kind, name, agent, ..
    } = view;
    match (kind.as_str(), agent) {
        ("skill", _) => Ok(Member::Skill { name }),
        ("server", _) => Ok(Member::Server { name }),
        ("plugin", Some(agent)) => Ok(Member::Plugin { name, agent }),
        _ => Err("this cannot be in a set".into()),
    }
}

impl Desk {
    pub fn sets(&self) -> Answer<Sets> {
        let context = self.context()?;
        let sets = self.engine.sets(&context).map_err(say)?;
        let sets = sets.into_iter().map(|set| SetView {
            on: set.is_on(),
            name: set.name,
            members: set
                .members
                .into_iter()
                .map(|one| view(one.member, one.on))
                .collect(),
        });
        let choices = self.engine.set_choices(&context).map_err(say)?;
        let choices = choices
            .into_iter()
            .map(|one| view(one.member, Some(one.on)));
        Ok(Sets {
            sets: sets.collect(),
            choices: choices.collect(),
        })
    }

    pub fn save_set(
        &self,
        before: Option<&str>,
        name: &str,
        members: Vec<MemberView>,
    ) -> Answer<()> {
        let members = members.into_iter().map(member).collect::<Answer<_>>()?;
        self.engine
            .save_set(&self.context()?, before, name, members)
            .map_err(say)
    }

    pub fn delete_set(&self, name: &str) -> Answer<()> {
        self.engine.delete_set(&self.context()?, name).map_err(say)
    }

    pub fn plan_set(&self, name: &str, switch: SetSwitch) -> Answer<SetPlanView> {
        self.stoppable(|| {
            let context = self.context()?;
            let change = match switch {
                SetSwitch::On => SetChange::On,
                SetSwitch::Off => SetChange::Off,
                SetSwitch::Only => SetChange::Only,
            };
            let plan = self.engine.plan_set(&context, name, change).map_err(say)?;
            let mut state = self.state();
            state.last_id += 1;
            let change = |one: &Switched| view(one.member.clone(), Some(one.on));
            let view = SetPlanView {
                id: state.last_id,
                name: name.into(),
                changes: plan.changes.iter().map(change).collect(),
                left: plan.left.iter().map(|line| visible(line)).collect(),
                critical: plan.critical(),
                refused: plan.refused().iter().map(ToString::to_string).collect(),
            };
            state.pending_set = Some((view.id, plan, context));
            Ok(view)
        })
    }

    pub fn apply_set(&self, id: u32, allow_critical: bool) -> Answer<()> {
        let pending = self
            .state()
            .pending_set
            .take_if(|(pending, ..)| *pending == id);
        let (_, plan, context) = pending.ok_or("this plan is no longer current; make a new one")?;
        let _changing = self.no_changes();
        let failed = self.engine.apply_set(&context, plan, allow_critical);
        let failed = failed.map_err(say)?;
        if failed.is_empty() {
            return Ok(());
        }
        Err(format!("Not everything worked. {}", failed.join(" ")))
    }
}
