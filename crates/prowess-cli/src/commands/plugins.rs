// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Plugins of the agents: listing, finding, installing and switching them.

use super::App;
use super::discover::{Found, Line, count_of, has_all, only_growing, this_week};
use super::servers::{once, one_or_all};
use crate::args::{ApprovalArgs, PluginArgs, PluginCommand, ReachArg};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, GREEN, YELLOW, clean, count, paint, path, severity, shorten};
use prowess_agents::{detect, find};
use prowess_engine::{
    EngineError, Grain, PluginChange, PluginOffer, PluginPlan, Recipe, ScopeContext, momentum,
};
use prowess_plugins::{Keeper, Parts, Place, Plugin, Reach, SHELVES, Sign};
use serde_json::json;

impl App<'_> {
    pub fn plugin(&self, command: PluginCommand) -> Result<Outcome, Failure> {
        match command {
            PluginCommand::List { agent } => self.list_plugins(&agent),
            PluginCommand::Search {
                words,
                agent,
                limit,
            } => self.search_plugins(&words, &agent, limit),
            PluginCommand::New {
                name,
                description,
                skill,
                server,
                author,
                license,
                out,
                scope,
            } => {
                let recipe = Recipe {
                    name,
                    description,
                    skills: skill,
                    servers: server,
                    author,
                    license,
                };
                self.make_plugin(&recipe, &out, scope.global)
            }
            PluginCommand::Show { id, agent } => self.show_plugin(&id, agent.as_deref()),
            PluginCommand::Install {
                id,
                agent,
                scope,
                allow_critical,
                approval,
            } => {
                let reach = match scope {
                    ReachArg::User => Reach::User,
                    ReachArg::Project => Reach::Project,
                    ReachArg::Local => Reach::Local,
                };
                self.install_plugin(&id, agent.as_deref(), reach, &approval, allow_critical)
            }
            PluginCommand::Enable(args) => self.change_plugins(&args, PluginChange::Enable),
            PluginCommand::Disable(args) => self.change_plugins(&args, PluginChange::Disable),
            PluginCommand::Remove(args) => self.change_plugins(&args, PluginChange::Remove),
            PluginCommand::Update(args) => self.change_plugins(&args, PluginChange::Update),
        }
    }

    pub fn install_plugin(
        &self,
        id: &str,
        agent: Option<&str>,
        reach: Reach,
        approval: &ApprovalArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.here()?;
        let offer = self.find_offer(id, agent)?;
        self.ui.progress("Looking into the plugin…");
        let plan = self.engine.plan_plugin_install(&context, &offer, reach)?;
        self.carry_out_plugins(&context, &[plan], approval, allow_critical)
    }

    /// The project if this is one, or else the user. Plugins of the user count
    /// in both.
    fn here(&self) -> Result<ScopeContext, Failure> {
        Ok(self.scopes(false)?.swap_remove(0))
    }

    pub fn agent_ids(&self, wanted: &[String]) -> Result<Vec<&'static str>, Failure> {
        let context = self.here()?;
        if wanted.is_empty() {
            let found = detect(self.engine.environment()).into_iter();
            return Ok(found.filter(|d| d.found()).map(|d| d.agent.id).collect());
        }
        let agents = self.choose_agents(wanted, &context)?;
        Ok(agents.into_iter().map(|agent| agent.id).collect())
    }

    fn list_plugins(&self, agents: &[String]) -> Result<Outcome, Failure> {
        let mut found = self.engine.plugins(&self.here()?);
        if !agents.is_empty() {
            let ids = self.agent_ids(agents)?;
            found.plugins.retain(|plugin| ids.contains(&plugin.agent));
        }
        let mut plugins: Vec<&Plugin> = found.plugins.iter().collect();
        plugins.sort_by_key(|plugin| plugin.agent);
        if plugins.is_empty() {
            self.ui
                .say("No plugins. `prowess plugin search` finds some.");
        }
        let mut agent = "";
        for plugin in plugins {
            if plugin.agent != agent {
                agent = plugin.agent;
                self.ui.say(paint(BOLD, name_of(agent)));
            }
            let mut notes = Vec::new();
            if !plugin.enabled {
                notes.push(paint(YELLOW, "off"));
            }
            match plugin.keeper {
                Keeper::User => {}
                Keeper::Account => notes.push("from your account".into()),
                Keeper::Agent => notes.push("comes with the agent".into()),
                Keeper::Hand => notes.push("set up by hand".into()),
            }
            if plugin.reach != Reach::User {
                notes.push("only in this project".into());
            }
            let version = plugin.version.as_deref().unwrap_or_default();
            self.ui.data(format!(
                "  {} {}{}",
                clean(&plugin.id),
                paint(DIM, clean(version)),
                if notes.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", notes.join(", "))
                }
            ));
            let inside = summary(&plugin.parts);
            if !inside.is_empty() {
                self.ui.data(paint(DIM, format!("    {inside}")));
            }
        }
        for (file, reason) in &found.unreadable {
            self.ui.warn(format!("{}: {}", path(file), clean(reason)));
        }
        let unreadable: Vec<_> = found
            .unreadable
            .iter()
            .map(|(path, reason)| json!({ "path": path, "reason": reason }))
            .collect();
        Outcome::ok(json!({ "plugins": found.plugins, "unreadable": unreadable }))
    }

    fn offers(&self, agents: &[&str]) -> Vec<PluginOffer> {
        self.ui.progress("Reading the lists of plugins…");
        let found = self.engine.plugin_offers(agents);
        for missing in &found.missing {
            self.ui.warn(clean(missing));
        }
        found.offers
    }

    /// Those with all the words, the ones that have them in their name first.
    pub fn fitting_plugins(&self, words: &[String], ids: &[&str]) -> Vec<PluginOffer> {
        let mut found = self.offers(ids);
        found.retain(|PluginOffer { offer, .. }| {
            let title = offer.title.as_deref().unwrap_or_default();
            let text = format!("{} {title} {}", offer.name, offer.description);
            has_all(&text.to_lowercase(), words)
        });
        found.sort_by_key(|one| !has_all(&one.offer.name.to_lowercase(), words));
        found
    }

    pub fn discover_plugins(&self, words: &[String], trending: bool, limit: usize) -> Found {
        let mut found = self.fitting_plugins(words, &self.agent_ids(&[])?);
        if trending {
            only_growing(&mut found, |one| {
                momentum(one.offer.week, one.offer.installs, Grain::Installs)
            });
        }
        let total = found.len();
        found.truncate(limit);
        let line = |one: &PluginOffer| {
            let offer = &one.offer;
            let installs = offer
                .installs
                .map(|many| count_of(many, "install") + &this_week(offer.week));
            let stars = offer.stars.map(|many| count_of(many, "star"));
            let agent = format!("for {}", name_of(one.agent));
            let notes: Vec<_> = [Some(agent), installs.or(stars)]
                .into_iter()
                .flatten()
                .collect();
            Line {
                name: id_of(one),
                note: notes.join(", "),
                description: offer.description.clone(),
            }
        };
        Ok((found.iter().map(line).collect(), total, json!(found)))
    }

    fn search_plugins(
        &self,
        words: &[String],
        agents: &[String],
        limit: usize,
    ) -> Result<Outcome, Failure> {
        let words: Vec<_> = words.iter().map(|word| word.to_lowercase()).collect();
        let ids = self.agent_ids(agents)?;
        let mut found = self.fitting_plugins(&words, &ids);
        let total = found.len();
        found.truncate(limit);
        for one in &found {
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, clean(&id_of(one))),
                paint(DIM, format!("for {}", name_of(one.agent)))
            ));
            // Names in the gallery are not unique.
            if let (true, Place::Git { url, .. }) = (one.market.is_empty(), &one.offer.place) {
                self.ui.data(format!("  {}", clean(url)));
            }
            let description = clean(&one.offer.description);
            self.ui.data(format!("  {}", shorten(&description, 100)));
        }
        if total > found.len() {
            self.ui.say(format!(
                "{} of {}. Add words, or raise --limit.",
                found.len(),
                count(total, "plugin")
            ));
        }
        if found.is_empty() {
            self.ui.say("Nothing found.");
        } else {
            for shelf in SHELVES.iter().filter(|s| ids.contains(&s.agent)) {
                let line = format!("{}: {}", name_of(shelf.agent), shelf.about);
                self.ui.say(paint(DIM, line));
            }
        }
        Outcome::ok(json!({ "plugins": found, "total": total }))
    }

    fn find_offer(&self, wanted: &str, agent: Option<&str>) -> Result<PluginOffer, Failure> {
        let agents: Vec<String> = agent.map(String::from).into_iter().collect();
        let mut found = self.offers(&self.agent_ids(&agents)?);
        let same = |one: &PluginOffer| {
            let repository = match &one.offer.place {
                Place::Git { url, .. } if one.market.is_empty() => url == wanted,
                _ => false,
            };
            id_of(one) == wanted || one.offer.name == wanted || repository
        };
        found.retain(same);
        match found.len() {
            0 => Err(Failure::new(
                "not-found",
                format!("no list has a plugin called `{}`", clean(wanted)),
            )
            .hint("`prowess plugin search` finds names")),
            1 => Ok(found.swap_remove(0)),
            _ => {
                let one = |one: &PluginOffer| match &one.offer.place {
                    Place::Git { url, .. } if one.market.is_empty() => clean(url),
                    _ => format!("{} --agent {}", clean(&id_of(one)), one.agent),
                };
                let names: Vec<_> = found.iter().take(8).map(one).collect();
                Err(
                    Failure::usage(format!("there are several called `{}`", clean(wanted)))
                        .hint(format!("say which: {}", names.join(", "))),
                )
            }
        }
    }

    pub(super) fn find_plugin(&self, id: &str, agent: Option<&str>) -> Result<Plugin, Failure> {
        let agents: Vec<String> = agent.map(String::from).into_iter().collect();
        let ids = match agent {
            Some(_) => self.agent_ids(&agents)?,
            None => Vec::new(),
        };
        let mut found = self.engine.plugins(&self.here()?).plugins;
        found.retain(|plugin| {
            (plugin.id == id || plugin.name == id)
                && (agent.is_none() || ids.contains(&plugin.agent))
        });
        let first = found
            .first()
            .ok_or_else(|| EngineError::NotInstalled(id.into()))?;
        let other = found
            .iter()
            .find(|p| (p.agent, &p.id) != (first.agent, &first.id));
        if let Some(other) = other {
            return Err(
                Failure::usage(format!("there are several called `{}`", clean(id))).hint(format!(
                    "say which: {} --agent {}, or {} --agent {}",
                    clean(&first.id),
                    first.agent,
                    clean(&other.id),
                    other.agent
                )),
            );
        }
        Ok(found.swap_remove(0))
    }

    fn show_plugin(&self, id: &str, agent: Option<&str>) -> Result<Outcome, Failure> {
        let plugin = self.find_plugin(id, agent)?;
        self.ui.data(format!(
            "{} {}",
            paint(BOLD, clean(&plugin.id)),
            paint(DIM, format!("in {}", name_of(plugin.agent)))
        ));
        if let Some(description) = &plugin.description {
            self.ui.data(format!("  {}", clean(description)));
        }
        if let Some(folder) = &plugin.path {
            self.ui.data(paint(DIM, format!("  {}", path(folder))));
        }
        self.show_parts(&plugin.parts);
        let signs = self.engine.plugin_signs(&plugin);
        self.show_plugin_signs(&signs);
        Outcome::ok(json!({ "plugin": plugin, "signs": signs }))
    }

    fn show_parts(&self, parts: &Parts) {
        let servers: Vec<String> = parts.servers.iter().map(|s| s.name.clone()).collect();
        for (what, names) in [
            ("Skills", &parts.skills),
            ("Commands", &parts.commands),
            ("Subagents", &parts.agents),
            ("MCP servers", &servers),
            ("Connectors", &parts.connectors),
            ("Language servers", &parts.languages),
            ("Programs", &parts.programs),
            ("Code", &parts.code),
        ] {
            if !names.is_empty() {
                self.ui
                    .say(format!("  {what}: {}", clean(&names.join(", "))));
            }
        }
        for hook in &parts.hooks {
            self.ui.say(format!(
                "  On {}: {}",
                clean(&hook.event),
                clean(&hook.what)
            ));
        }
    }

    /// The same sign in many files is one line.
    fn show_plugin_signs(&self, signs: &[Sign]) {
        let mut shown: Vec<(&Sign, usize)> = Vec::new();
        for sign in signs {
            let same = |(other, _): &&mut (&Sign, usize)| {
                (&other.rule, &other.title) == (&sign.rule, &sign.title)
            };
            match shown.iter_mut().find(same) {
                Some((_, many)) => *many += 1,
                None => shown.push((sign, 1)),
            }
        }
        for (sign, many) in shown {
            let more = match many {
                1 => String::new(),
                _ => format!(", and {}", count(many - 1, "more place")),
            };
            let place = if sign.place.is_empty() {
                String::new()
            } else {
                paint(DIM, format!(" ({}{more})", clean(&sign.place)))
            };
            self.ui.data(format!(
                "  {} {}{place}. {}",
                severity(sign.severity),
                clean(&sign.title),
                clean(&sign.advice)
            ));
        }
    }

    fn change_plugins(&self, args: &PluginArgs, change: PluginChange) -> Result<Outcome, Failure> {
        let context = self.here()?;
        let mut plans: Vec<PluginPlan> = Vec::new();
        for id in once(&args.ids) {
            let plugin = self.find_plugin(id, args.agent.as_deref())?;
            // It can be named in two ways.
            let is_same = |plan: &PluginPlan| plan.agent == plugin.agent && plan.id == plugin.id;
            if plans.iter().any(is_same) {
                continue;
            }
            let plan = self
                .engine
                .plan_plugin_change(&context, plugin.agent, &plugin.id, change);
            plans.push(plan?);
        }
        self.carry_out_plugins(&context, &plans, &args.approval, false)
    }

    pub fn show_plugin_plan(&self, plan: &PluginPlan) {
        let verb = match plan.change {
            None => "Install",
            Some(PluginChange::Enable) => "Turn on",
            Some(PluginChange::Disable) => "Turn off",
            Some(PluginChange::Remove) => "Remove",
            Some(PluginChange::Update) => "Update",
        };
        self.ui.say(format!(
            "{verb} {} for {}",
            paint(BOLD, clean(&plan.name)),
            name_of(plan.agent)
        ));
        if plan.change.is_none() {
            let source = plan.source.as_deref().unwrap_or_default();
            let revision = plan.revision.as_deref().map(|id| &id[..id.len().min(12)]);
            self.ui.say(paint(
                DIM,
                format!("  from {} {}", clean(source), revision.unwrap_or_default()),
            ));
            self.show_parts(&plan.parts);
        }
        self.show_plugin_signs(&plan.signs);
        self.ui.say("Prowess will run:");
        for command in plan.commands() {
            self.ui.say(format!("  {}", clean(&command)));
        }
    }

    /// Asks once for all of them.
    pub fn carry_out_plugins(
        &self,
        context: &ScopeContext,
        plans: &[PluginPlan],
        approval: &ApprovalArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        for plan in plans {
            self.show_plugin_plan(plan);
        }
        let by_agent = |plan: &PluginPlan| {
            !matches!(
                plan.change,
                Some(PluginChange::Enable | PluginChange::Disable)
            )
        };
        if plans.iter().any(by_agent) {
            self.ui.say(paint(
                DIM,
                "The agent does this itself, so `prowess rollback` cannot undo it.",
            ));
        }
        let critical = plans.iter().filter(|plan| plan.is_critical());
        let blocked: Vec<String> = critical.map(|plan| plan.name.clone()).collect();
        let blocked = if allow_critical { Vec::new() } else { blocked };
        let refused: Vec<_> = plans.iter().flat_map(PluginPlan::refused).collect();
        if approval.dry_run || refused.is_empty() {
            for plan in plans {
                self.show_violations(&plan.violations);
            }
        }
        if approval.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            let fine = blocked.is_empty() && refused.is_empty();
            let code = if fine { 0 } else { exit::BLOCKED };
            let documents = plans.iter().map(|plan| document(plan, None)).collect();
            return Outcome::with(one_or_all(documents), code);
        }
        if !blocked.is_empty() {
            return Err(EngineError::Blocked(blocked).into());
        }
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused).into());
        }
        self.ui.confirm("Go ahead?", approval.yes)?;
        let mut documents = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        for plan in plans {
            self.ui
                .progress(format!("Waiting for {}…", name_of(plan.agent)));
            let done = match self.engine.apply_plugin(context, plan, allow_critical) {
                Ok(done) => done,
                Err(error) => return Err(self.stopped(&plan.name, &names, error)),
            };
            if !done.different.is_empty() {
                self.ui.warn(format!(
                    "what was installed is not what you were shown. Different: {}",
                    clean(&done.different.join(", "))
                ));
            }
            names.push(&plan.name);
            documents.push(document(plan, Some(&done.different)));
        }
        self.ui.say(format!(
            "{} {}",
            paint(GREEN, "Done."),
            paint(DIM, "The agent notices it at its next start.")
        ));
        Outcome::ok(one_or_all(documents))
    }
}

/// `different` once it was applied.
fn document(plan: &PluginPlan, different: Option<&[String]>) -> serde_json::Value {
    json!({
        "agent": plan.agent,
        "id": plan.id,
        "change": plan.change,
        "parts": plan.parts,
        "signs": plan.signs,
        "source": plan.source,
        "revision": plan.revision,
        "commands": plan.commands(),
        "violations": plan.violations,
        "applied": different.is_some(),
        "different": different.unwrap_or_default(),
    })
}

fn name_of(agent: &str) -> &str {
    find(agent).map_or(agent, |agent| agent.name)
}

pub fn id_of(one: &PluginOffer) -> String {
    one.id()
}

/// `3 skills, 1 hook`
fn summary(parts: &Parts) -> String {
    [
        (parts.skills.len(), "skill"),
        (parts.commands.len(), "command"),
        (parts.agents.len(), "subagent"),
        (parts.hooks.len(), "hook"),
        (parts.servers.len(), "MCP server"),
        (parts.connectors.len(), "connector"),
        (parts.languages.len(), "language server"),
        (parts.programs.len(), "program"),
    ]
    .into_iter()
    .filter(|(many, _)| *many > 0)
    .map(|(many, what)| count(many, what))
    .collect::<Vec<_>>()
    .join(", ")
}
