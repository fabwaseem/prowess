// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills, servers and plugins that are turned on and off together.

use super::App;
use crate::args::{ApprovalArgs, SetCommand, SetMembers};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, GREEN, clean, paint};
use prowess_engine::{EngineError, Member, ScopeContext, SetChange, SetState, Switched};
use serde_json::json;
use std::collections::BTreeSet;

impl App<'_> {
    pub fn sets(&self, command: Option<SetCommand>, global: bool) -> Result<Outcome, Failure> {
        let context = self.scope(global)?;
        match command {
            None | Some(SetCommand::List) => self.list_sets(&context),
            Some(SetCommand::Create {
                name,
                members,
                current,
            }) => {
                let mut chosen = Self::members(&self.things(&context)?, &members)?;
                if current {
                    let here = self.engine.set_choices(&context)?.into_iter();
                    chosen.extend(here.filter(|one| one.on).map(|one| one.member));
                }
                if chosen.is_empty() {
                    let hint = "name what belongs to it, as in --skills pdf,docx --servers linear, or use --current";
                    return Err(Failure::usage("the set would be empty").hint(hint));
                }
                self.engine.save_set(&context, None, &name, chosen)?;
                self.say_saved(&context, &name)
            }
            Some(SetCommand::Add { name, members }) => {
                let more = Self::members(&self.things(&context)?, &members)?;
                self.edit_set(&context, &name, |set| set.extend(more))
            }
            Some(SetCommand::Take { name, members }) => {
                let set = self.set(&context, &name)?;
                let mut gone = BTreeSet::new();
                // What is not installed any more can be taken out as well.
                for one in &set.members {
                    let (list, id) = match &one.member {
                        Member::Skill { name } => (&members.skills, name),
                        Member::Server { name } => (&members.servers, name),
                        Member::Plugin { name, .. } => (&members.plugins, name),
                    };
                    if list.contains(id) {
                        gone.insert(one.member.clone());
                    }
                }
                self.edit_set(&context, &name, |set| set.retain(|one| !gone.contains(one)))
            }
            Some(SetCommand::Delete { name }) => {
                self.engine.delete_set(&context, &name)?;
                self.ui.say("Deleted. What was in it stays as it is.");
                Outcome::ok(json!({ "set": name }))
            }
            Some(SetCommand::Share { name, to }) => {
                let saved = self.engine.share_set(&name, &self.cwd.join(to))?;
                self.say_setup(saved)
            }
            Some(SetCommand::On { name, approval }) => {
                self.switch_set(&context, &name, SetChange::On, &approval)
            }
            Some(SetCommand::Off { name, approval }) => {
                self.switch_set(&context, &name, SetChange::Off, &approval)
            }
            Some(SetCommand::Only { name, approval }) => {
                self.switch_set(&context, &name, SetChange::Only, &approval)
            }
        }
    }

    fn set(&self, context: &ScopeContext, name: &str) -> Result<SetState, Failure> {
        let mut sets = self.engine.sets(context)?.into_iter();
        let found = sets.find(|set| set.name.to_lowercase() == name.trim().to_lowercase());
        found.ok_or_else(|| EngineError::NoSuchSet(name.into()).into())
    }

    fn edit_set(
        &self,
        context: &ScopeContext,
        name: &str,
        edit: impl FnOnce(&mut BTreeSet<Member>),
    ) -> Result<Outcome, Failure> {
        let set = self.set(context, name)?;
        let mut members = set.members.into_iter().map(|one| one.member).collect();
        edit(&mut members);
        let engine = &self.engine;
        engine.save_set(context, Some(&set.name), &set.name, members)?;
        self.say_saved(context, &set.name)
    }

    fn say_saved(&self, context: &ScopeContext, name: &str) -> Result<Outcome, Failure> {
        let set = self.set(context, name)?;
        self.show_set(&set);
        Outcome::ok(json!({ "set": set }))
    }

    fn things(&self, context: &ScopeContext) -> Result<BTreeSet<Member>, Failure> {
        let here = self.engine.set_choices(context)?.into_iter();
        Ok(here.map(|one| one.member).collect())
    }

    /// What is named has to be there.
    pub(super) fn members(
        here: &BTreeSet<Member>,
        named: &SetMembers,
    ) -> Result<BTreeSet<Member>, Failure> {
        let mut chosen = BTreeSet::new();
        for one in here {
            let (names, full) = match one {
                Member::Skill { name } => (&named.skills, name),
                Member::Server { name } => (&named.servers, name),
                Member::Plugin { name, .. } => (&named.plugins, name),
            };
            let short = full.split_once('@').map_or("", |(short, _)| short);
            if names.iter().any(|name| name == full || name == short) {
                chosen.insert(one.clone());
            }
        }
        let has = |name: &str, kind: fn(&Member) -> bool| {
            let mut all = chosen.iter().filter(|one| kind(one));
            all.any(|one| one.name() == name || one.name().starts_with(&format!("{name}@")))
        };
        let skill = |name: &&String| !has(name, |one| matches!(one, Member::Skill { .. }));
        let server = |name: &&String| !has(name, |one| matches!(one, Member::Server { .. }));
        let plugin = |name: &&String| !has(name, |one| matches!(one, Member::Plugin { .. }));
        let missing = named.skills.iter().find(skill);
        let missing = missing.or_else(|| named.servers.iter().find(server));
        if let Some(name) = missing.or_else(|| named.plugins.iter().find(plugin)) {
            return Err(EngineError::NotInstalled(name.clone()).into());
        }
        Ok(chosen)
    }

    fn list_sets(&self, context: &ScopeContext) -> Result<Outcome, Failure> {
        let sets = self.engine.sets(context)?;
        for set in &sets {
            self.show_set(set);
        }
        if sets.is_empty() {
            self.ui.say(
                "No sets here. `prowess set create <name> --current` makes one of what is on now.",
            );
        }
        Outcome::ok(json!({ "sets": sets }))
    }

    fn show_set(&self, set: &SetState) {
        let state = match set.is_on() {
            Some(true) => "on",
            Some(false) => "off",
            None if set.members.iter().all(|one| one.on.is_none()) => "nothing in it is installed",
            None => "partly on",
        };
        self.ui.data(format!(
            "{} {}",
            paint(BOLD, clean(&set.name)),
            paint(DIM, state)
        ));
        for one in &set.members {
            let note = match one.on {
                Some(true) => "",
                Some(false) => "  off",
                None => "  not installed any more",
            };
            self.ui
                .data(format!("  {}{}", describe(&one.member), paint(DIM, note)));
        }
    }

    fn switch_set(
        &self,
        context: &ScopeContext,
        name: &str,
        change: SetChange,
        approval: &ApprovalArgs,
    ) -> Result<Outcome, Failure> {
        let plan = self.engine.plan_set(context, name, change)?;
        let data = |failed: Option<&[String]>| {
            json!({
                "changes": plan.changes,
                "left": plan.left,
                "applied": failed.is_some(),
                "failed": failed.unwrap_or_default(),
            })
        };
        for Switched { member, on } in &plan.changes {
            let verb = if *on { "Turn on " } else { "Turn off" };
            self.ui.say(format!("{verb} {}", describe(member)));
        }
        for reason in &plan.left {
            self.ui.warn(format!("left alone: {}", clean(reason)));
        }
        if plan.is_empty() {
            self.ui.say("Nothing to do.");
            return Outcome::ok(data(None));
        }
        let (critical, refused) = (plan.critical(), plan.refused());
        if approval.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            let fine = critical.is_empty() && refused.is_empty();
            return Outcome::with(data(None), if fine { 0 } else { exit::BLOCKED });
        }
        if !critical.is_empty() {
            return Err(EngineError::Blocked(critical).into());
        }
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused).into());
        }
        self.ui.confirm("Go ahead?", approval.yes)?;
        let mut document = data(Some(&[]));
        let failed = self.engine.apply_set(context, plan, false)?;
        for reason in &failed {
            self.ui.warn(clean(reason));
        }
        document["failed"] = json!(failed);
        if failed.is_empty() {
            self.ui.say(format!(
                "{} {}",
                paint(GREEN, "Done."),
                paint(DIM, "Agents notice it at their next start.")
            ));
        }
        Outcome::with(document, u8::from(!failed.is_empty()))
    }
}

pub(super) fn describe(member: &Member) -> String {
    match member {
        Member::Skill { name } => format!("skill {}", clean(name)),
        Member::Server { name } => format!("MCP server {}", clean(name)),
        Member::Plugin { name, agent } => format!("plugin {} of {}", clean(name), clean(agent)),
    }
}
