// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! MCP servers: finding, adding, sharing and removing them.

use super::App;
use super::change::global_flag;
use crate::args::{AddServer, ChangeArgs, ServerCommand};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, YELLOW, clean, count, paint, path, severity};
use prowess_agents::Agent;
use prowess_engine::{EngineError, ScopeContext, ServerAction, ServerCopy, ServerPlan, StepKind};
use prowess_servers::{Finding, Link, Offer, Status, Upkeep, Value, Way};
use serde_json::json;
use std::collections::BTreeMap;
use std::time::Duration;

impl App<'_> {
    pub fn server(&self, command: ServerCommand) -> Result<Outcome, Failure> {
        match command {
            ServerCommand::List { scope } => self.list_servers(scope.global),
            ServerCommand::Check { scope } => self.check_servers(scope.global),
            ServerCommand::Search { words, limit } => self.search_servers(&words.join(" "), limit),
            ServerCommand::Show { name } => self.show_server(&name),
            ServerCommand::Add(args) => self.add_server(&args),
            ServerCommand::Try {
                name,
                agent,
                timeout,
                yes,
                allow_critical,
                scope,
            } => {
                let context = self.scope(scope.global)?;
                let agent = match agent {
                    Some(id) => Some(self.choose_agents(&[id], &context)?[0].id),
                    None => None,
                };
                let limit = Duration::from_secs(timeout);
                self.try_server(&context, &name, agent, limit, yes, allow_critical)
            }
            ServerCommand::Share {
                names,
                agent,
                from,
                change,
                allow_critical,
            } => self.share_servers(&names, &agent, from.as_deref(), &change, allow_critical),
            ServerCommand::Remove {
                names,
                agent,
                change,
            } => self.change_servers(&names, &ServerAction::Remove, &agent, &change),
            ServerCommand::Disable {
                names,
                agent,
                change,
            } => self.change_servers(&names, &ServerAction::Disable, &agent, &change),
            ServerCommand::Enable {
                names,
                agent,
                change,
            } => self.change_servers(&names, &ServerAction::Enable, &agent, &change),
            ServerCommand::Protect {
                names,
                agent,
                back,
                change,
            } => self.protect_servers(&names, back, &agent, &change),
            ServerCommand::Keys { forget, yes } => self.kept_keys(forget.as_deref(), yes),
            ServerCommand::History { scope } => {
                let records = self.engine.server_history(&self.scope(scope.global)?)?;
                if records.is_empty() {
                    self.ui.say("No changes to servers can be undone.");
                }
                for record in &records {
                    self.ui.data(format!(
                        "{:>4}  {} {} for {}",
                        record.id,
                        verb(record.kind),
                        paint(BOLD, clean(&record.name)),
                        record.agents.join(", ")
                    ));
                }
                Outcome::ok(json!({ "changes": records }))
            }
            ServerCommand::Undo { id, scope } => {
                let record = self.engine.undo_server(&self.scope(scope.global)?, id)?;
                self.ui.say(format!(
                    "Undone: {} {} for {}.",
                    verb(record.kind),
                    clean(&record.name),
                    record.agents.join(", ")
                ));
                Outcome::ok(json!({ "undone": record }))
            }
        }
    }

    fn list_servers(&self, global: bool) -> Result<Outcome, Failure> {
        let mut scopes = Vec::new();
        let upkeep = self.engine.known_upkeep()?;
        for context in self.scopes(global)? {
            let list = self.engine.servers(&context);
            let heading = format!("For this {} ({})", context.label(), path(&context.base));
            self.ui.say(paint(BOLD, heading));
            if list.servers.is_empty() {
                self.ui.say("  no MCP servers");
            }
            // The same server in several agents is one line.
            let mut shown: Vec<(&ServerCopy, Vec<String>)> = Vec::new();
            for copy in &list.servers {
                let off = if copy.entry.enabled { "" } else { " (off)" };
                let private = if copy.private { " (only you)" } else { "" };
                let agent = format!("{}{off}{private}", copy.agent);
                let same = shown.iter_mut().find(|(other, _)| {
                    other.entry.name == copy.entry.name && other.entry.link == copy.entry.link
                });
                match same {
                    Some((_, agents)) => agents.push(agent),
                    None => shown.push((copy, vec![agent])),
                }
            }
            for (copy, agents) in shown {
                let link = match &copy.entry.link {
                    Ok(link) if link.guarded().is_some() => {
                        format!("{}  (keys in the system's safe)", link.itself().shown())
                    }
                    Ok(link) => link.shown(),
                    Err(reason) => format!("not understood: {reason}"),
                };
                self.ui.data(format!(
                    "  {}  {}",
                    paint(BOLD, clean(&copy.entry.name)),
                    paint(DIM, agents.join(", "))
                ));
                self.ui.data(format!("    {}", clean(&link)));
                self.show_signs(&copy.findings);
                if let Some(known) = copy.entry.link.as_ref().ok().and_then(&upkeep) {
                    self.show_upkeep(&known);
                }
            }
            for (file, reason) in &list.unreadable {
                self.ui.warn(format!("{}: {}", path(file), clean(reason)));
            }
            scopes.push(json!({ "scope": context.scope, "base": context.base, "list": list }));
        }
        Outcome::ok(json!({ "scopes": scopes }))
    }

    fn show_upkeep(&self, upkeep: &Upkeep) {
        let Some(problem) = upkeep.problem() else {
            return;
        };
        let color = if upkeep.is_dangerous() { RED } else { YELLOW };
        let line = format!("{}. {}.", paint(color, problem), upkeep.advice());
        self.ui.data(format!("    {line}"));
        if let Some(note) = &upkeep.note {
            let note = format!("They say: {}", clean(note));
            self.ui.data(paint(DIM, format!("    {note}")));
        }
    }

    fn check_servers(&self, global: bool) -> Result<Outcome, Failure> {
        self.ui
            .progress("Asking npm, PyPI, GitHub and osv.dev about the packages…");
        let report = self.engine.check_upkeep(&self.scopes(global)?)?;
        for server in &report.checked {
            let source = match (&server.upkeep.repository, server.upkeep.source_checked) {
                _ if server.upkeep.problem().is_some() => String::new(),
                (Some(repository), true) => format!(" and {}", clean(repository)),
                _ => ", its source was not checked".into(),
            };
            let line = match server.upkeep.problem() {
                Some(_) => paint(DIM, clean(&server.package)),
                None => paint(
                    DIM,
                    format!("nothing against {}{source}", clean(&server.package)),
                ),
            };
            self.ui
                .data(format!("  {}  {line}", paint(BOLD, clean(&server.name))));
            self.show_upkeep(&server.upkeep);
        }
        for (name, reason) in &report.failed {
            self.ui
                .warn(format!("not checked: {}: {}", clean(name), clean(reason)));
        }
        if !report.others.is_empty() {
            let names = clean(&report.others.join(", "));
            self.ui.say(format!(
                "Not packages of npm or PyPI, so there is nobody to ask: {names}"
            ));
        }
        if report.checked.is_empty() && report.failed.is_empty() && report.others.is_empty() {
            self.ui.say("There are no MCP servers here.");
        }
        Outcome::ok(json!(report))
    }

    pub fn show_signs(&self, findings: &[Finding]) {
        for finding in findings {
            self.ui.data(format!(
                "    {} {}. {}.",
                severity(finding.severity),
                finding.title,
                clean(&finding.advice)
            ));
        }
    }

    fn search_servers(&self, words: &str, limit: usize) -> Result<Outcome, Failure> {
        let registry = self.engine.registry();
        self.ui.progress(format!("Asking {}…", registry.address()));
        let found = registry.search(words, limit).map_err(EngineError::from)?;
        if found.is_empty() {
            self.ui
                .say("Nothing found. The registry only searches the names of servers.");
        }
        for offer in &found {
            let note = match (offer.status, offer.ways.is_empty()) {
                (Status::Active, false) => String::new(),
                (Status::Active, true) => paint(DIM, " (Prowess cannot set this one up)"),
                _ => paint(YELLOW, " (deprecated)"),
            };
            self.ui.data(format!(
                "{} {}{note}",
                paint(BOLD, clean(&offer.name)),
                paint(DIM, clean(&offer.version))
            ));
            self.ui.data(format!("  {}", clean(&offer.description)));
        }
        if !found.is_empty() {
            self.ui.say(paint(
                DIM,
                "From the MCP registry. Anyone can publish there: a name proves who published a server, not that it is good.",
            ));
        }
        Outcome::ok(json!({ "servers": found }))
    }

    fn look_up(&self, name: &str) -> Result<Offer, Failure> {
        let registry = self.engine.registry();
        self.ui.progress(format!("Asking {}…", registry.address()));
        Ok(registry.server(name, None).map_err(EngineError::from)?)
    }

    fn show_server(&self, name: &str) -> Result<Outcome, Failure> {
        let offer = self.look_up(name)?;
        self.introduce(&offer);
        for (index, way) in offer.ways.iter().enumerate() {
            self.ui
                .data(format!("{}. {}", index + 1, paint(BOLD, clean(&way.what))));
            for field in &way.fields {
                let kind = match (field.required, field.secret) {
                    (true, true) => "needed, secret",
                    (true, false) => "needed",
                    (false, true) => "optional, secret",
                    (false, false) => "optional",
                };
                self.ui.data(format!(
                    "     {} {} {}",
                    paint(CYAN, clean(&field.key)),
                    paint(DIM, format!("({kind})")),
                    clean(&field.description)
                ));
                if !field.choices.is_empty() {
                    let choices = clean(&field.choices.join(", "));
                    self.ui.data(format!("       one of: {choices}"));
                }
            }
        }
        if offer.ways.is_empty() {
            self.ui
                .say("Prowess cannot set this one up. Follow its own instructions.");
        } else {
            let name = clean(&offer.name);
            self.ui
                .say(format!("Add it with `prowess server add {name}`."));
        }
        Outcome::ok(json!({ "server": offer }))
    }

    fn introduce(&self, offer: &Offer) {
        self.ui.say(format!(
            "{} {}",
            paint(BOLD, clean(&offer.name)),
            paint(DIM, clean(&offer.version))
        ));
        self.ui.say(format!("  {}", clean(&offer.description)));
        if let Some(address) = offer.repository.as_ref().or(offer.website.as_ref()) {
            self.ui.say(format!("  {}", clean(address)));
        }
        if offer.status != Status::Active {
            let why = offer.message.as_deref().unwrap_or("no reason is given");
            self.ui.warn(format!("it is deprecated: {}", clean(why)));
        }
    }

    fn add_server(&self, args: &AddServer) -> Result<Outcome, Failure> {
        self.add_server_to(&self.scope(args.change.scope.global)?, args)
    }

    pub fn add_server_to(
        &self,
        context: &ScopeContext,
        args: &AddServer,
    ) -> Result<Outcome, Failure> {
        let agents = self.choose_agents(&args.agent, context)?;
        let what = args.address.as_deref().unwrap_or(&args.what);
        let given = args
            .name
            .clone()
            .or(args.address.is_some().then(|| args.what.clone()));
        let is_address = what.starts_with("https://") || what.starts_with("http://");
        let (name, link) = if let [command, rest @ ..] = args.command.as_slice() {
            only(&args.header, "--header", "an address")?;
            only(&args.set, "--set", "a server from the registry")?;
            let env = args.env.iter().map(|text| variable(text));
            let link = Link::Local {
                command: command.clone(),
                args: rest.to_vec(),
                env: env.collect::<Result<_, _>>()?,
                cwd: None,
            };
            (what.to_string(), link)
        } else if is_address {
            only(&args.env, "--env", "a command")?;
            only(&args.set, "--set", "a server from the registry")?;
            let headers = args.header.iter().map(|text| header(text));
            let headers = headers.collect::<Result<_, _>>()?;
            let url = what.to_string();
            let link = if args.sse {
                Link::Sse { url, headers }
            } else {
                Link::Http { url, headers }
            };
            let name = given.clone().or_else(|| link.suggested_name());
            let name = name.ok_or_else(|| {
                Failure::usage("the address has no name in it").hint("give one with --name")
            })?;
            (name, link)
        } else if what.contains('/') && args.address.is_none() {
            only(&args.env, "--env", "a command")?;
            only(&args.header, "--header", "an address")?;
            let offer = self.look_up(what)?;
            self.introduce(&offer);
            let way = way(&offer, args.option)?;
            let answers = self.answers(way, &args.set)?;
            let link = way.fill(&answers).map_err(EngineError::from)?;
            (offer.short_name().to_string(), link)
        } else {
            return Err(Failure::usage(format!(
                "`{}` is not a name from the registry or an address",
                clean(what)
            ))
            .hint("`prowess server search` finds names; a command of your own goes after `--`"));
        };
        let name = given.unwrap_or(name);
        let action = ServerAction::Put {
            link,
            replace: args.change.force,
        };
        let plan = self.engine.plan_server(context, &name, action, &agents)?;
        self.carry_out_servers(context, &[plan], &args.change, args.allow_critical)
    }

    /// What was given with `--set`. Secrets that were not are read from the
    /// environment, and other things are asked for.
    fn answers(&self, way: &Way, given: &[String]) -> Result<BTreeMap<String, String>, Failure> {
        let mut answers = BTreeMap::new();
        for text in given {
            let (key, value) = text
                .split_once('=')
                .ok_or_else(|| Failure::usage("--set needs KEY=VALUE"))?;
            if !way.fields.iter().any(|field| field.key == key) {
                let known: Vec<_> = way.fields.iter().map(|field| clean(&field.key)).collect();
                return Err(Failure::usage(format!(
                    "the server does not ask for `{}`",
                    clean(key)
                ))
                .hint(format!("it asks for: {}", known.join(", "))));
            }
            answers.insert(key.to_string(), value.to_string());
        }
        way.keys_from_environment(&mut answers);
        for field in &way.fields {
            let open = !answers.contains_key(&field.key) && field.default.is_none();
            if open && field.required && self.ui.interactive() {
                let answer = self.ui.ask(&format!(
                    "{} {}:",
                    paint(BOLD, clean(&field.key)),
                    clean(&field.description)
                ))?;
                answers.insert(field.key.clone(), answer);
            }
        }
        Ok(answers)
    }

    fn share_servers(
        &self,
        names: &[String],
        wanted: &[String],
        from: Option<&str>,
        change: &ChangeArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(change.scope.global)?;
        let agents = self.choose_agents(wanted, &context)?;
        let from = match from {
            Some(id) => Some(self.choose_agents(&[id.into()], &context)?[0].id),
            None => None,
        };
        let copies = self.engine.servers(&context).servers;
        let mut plans = Vec::new();
        for name in once(names) {
            let action = ServerAction::Put {
                link: link_to_share(&copies, name, from)?,
                replace: change.force,
            };
            plans.push(self.engine.plan_server(&context, name, action, &agents)?);
        }
        self.carry_out_servers(&context, &plans, change, allow_critical)
    }

    fn change_servers(
        &self,
        names: &[String],
        action: &ServerAction,
        wanted: &[String],
        change: &ChangeArgs,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(change.scope.global)?;
        let agents: Vec<&'static Agent> = if wanted.is_empty() {
            prowess_agents::agents()
        } else {
            self.choose_agents(wanted, &context)?
        };
        let mut plans = Vec::new();
        for name in once(names) {
            let plan = self
                .engine
                .plan_server(&context, name, action.clone(), &agents);
            plans.push(plan?);
        }
        if matches!(action, ServerAction::Remove) && wanted.is_empty() {
            for relation in self.engine.relations(&context)? {
                if names.contains(&relation.server) {
                    self.ui.say(format!(
                        "The skill {skill} goes with it. To remove both: `prowess remove {skill} --all-copies --with-servers{}`",
                        global_flag(&context),
                        skill = clean(&relation.skill)
                    ));
                }
            }
        }
        self.carry_out_servers(&context, &plans, change, false)
    }

    pub fn show_server_plan(&self, plan: &ServerPlan) {
        for step in &plan.steps {
            self.ui.say(format!(
                "{} {} for {}",
                verb(step.kind),
                paint(BOLD, clean(&plan.name)),
                step.agents.join(", ")
            ));
            self.ui
                .say(paint(DIM, format!("    in {}", path(&step.path))));
        }
        if let Some(link) = plan.link.as_ref().filter(|_| !plan.is_empty()) {
            let what = match link {
                Link::Local { .. } => "The agent will run",
                _ => "The agent will connect to",
            };
            self.ui.say(format!("{what}: {}", clean(&link.shown())));
            self.show_signs(&plan.findings);
        }
        for skipped in &plan.skipped {
            self.ui
                .warn(format!("not {}: {}", skipped.agent, clean(&skipped.reason)));
        }
        for note in &plan.notes {
            self.ui.warn(note);
        }
        if !plan.unset.is_empty() && !plan.is_empty() {
            self.ui.warn(format!(
                "set {} in your environment before you start the agent",
                paint(BOLD, plan.unset.join(", "))
            ));
        }
    }

    /// Asks once for all of them. Each can be undone by itself.
    fn carry_out_servers(
        &self,
        context: &ScopeContext,
        plans: &[ServerPlan],
        args: &ChangeArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        for plan in plans {
            self.show_server_plan(plan);
        }
        let documents = |changes: &[Option<u64>]| {
            let document = |(plan, change): (&ServerPlan, &Option<u64>)| json!({ "plan": plan, "change": change, "applied": change.is_some() });
            one_or_all(plans.iter().zip(changes).map(document).collect())
        };
        let mut changes = vec![None; plans.len()];
        if plans.iter().all(ServerPlan::is_empty) {
            self.ui.say("Nothing to do.");
            return Outcome::ok(documents(&changes));
        }
        let critical = plans.iter().filter(|plan| plan.is_critical());
        let blocked: Vec<String> = critical.map(|plan| plan.name.clone()).collect();
        let blocked = if allow_critical { Vec::new() } else { blocked };
        let refused: Vec<_> = plans.iter().flat_map(ServerPlan::refused).collect();
        if args.dry_run || refused.is_empty() {
            for plan in plans {
                self.show_violations(&plan.violations);
            }
        }
        if args.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            let fine = blocked.is_empty() && refused.is_empty();
            return Outcome::with(documents(&changes), if fine { 0 } else { exit::BLOCKED });
        }
        if !blocked.is_empty() {
            return Err(EngineError::Blocked(blocked).into());
        }
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused).into());
        }
        self.ui.confirm("Go ahead?", args.yes)?;
        let todo = plans.iter().zip(&mut changes);
        let mut done: Vec<&str> = Vec::new();
        for (plan, change) in todo.filter(|(plan, _)| !plan.is_empty()) {
            match self.engine.apply_server(context, plan, allow_critical) {
                Ok(id) => *change = Some(id),
                Err(error) => return Err(self.stopped(&plan.name, &done, error)),
            }
            done.push(&plan.name);
        }
        let undo = if done.len() > 1 {
            "Undo one of them with a number from `prowess server history"
        } else {
            "Undo with `prowess server undo"
        };
        let hint = format!(
            "Agents notice it at their next start. {undo}{}`.",
            global_flag(context)
        );
        self.ui
            .say(format!("{} {}", paint(GREEN, "Done."), paint(DIM, hint)));
        Outcome::ok(documents(&changes))
    }

    /// Says what was done before something went wrong.
    pub fn stopped(&self, name: &str, done: &[&str], error: EngineError) -> Failure {
        if !done.is_empty() {
            self.ui.warn(format!(
                "stopped at {}; already done: {}",
                clean(name),
                clean(&done.join(", "))
            ));
        }
        error.into()
    }
}

/// Each name once, in the order given.
pub fn once(names: &[String]) -> impl Iterator<Item = &String> {
    let is_first = |(at, name): &(usize, &String)| !names[..*at].contains(name);
    names
        .iter()
        .enumerate()
        .filter(is_first)
        .map(|(_, name)| name)
}

/// What a command about one thing has always answered, or a list.
pub fn one_or_all(mut documents: Vec<serde_json::Value>) -> serde_json::Value {
    match documents.len() {
        1 => documents.swap_remove(0),
        _ => json!({ "changes": documents }),
    }
}

fn link_to_share(copies: &[ServerCopy], name: &str, from: Option<&str>) -> Result<Link, Failure> {
    let mut copies = copies
        .iter()
        .filter(|copy| copy.entry.name == name && from.is_none_or(|from| copy.agent == from));
    let first = copies
        .next()
        .ok_or_else(|| EngineError::NoSuchServer(name.into()))?;
    if let Some(other) = copies.find(|copy| copy.entry.link != first.entry.link) {
        return Err(Failure::usage(format!(
            "{} and {} have different servers called `{}`",
            first.agent,
            other.agent,
            clean(name)
        ))
        .hint("say whose counts with --from"));
    }
    first.entry.link.clone().map_err(|reason| {
        Failure::new(
            "server-file",
            format!("cannot share `{}`: {reason}", clean(name)),
        )
    })
}

fn verb(kind: StepKind) -> String {
    match kind {
        StepKind::Add => paint(GREEN, "add"),
        StepKind::Replace => paint(CYAN, "replace"),
        StepKind::Remove => paint(RED, "remove"),
        StepKind::Enable => paint(GREEN, "turn on"),
        StepKind::Disable => paint(YELLOW, "turn off"),
    }
}

fn way(offer: &Offer, option: usize) -> Result<&Way, Failure> {
    let known = option
        .checked_sub(1)
        .and_then(|index| offer.ways.get(index));
    known.ok_or_else(|| {
        if offer.ways.is_empty() {
            return Failure::new("not-found", "Prowess cannot set this server up")
                .hint("follow its own instructions, then `prowess server share` works");
        }
        Failure::usage(format!("there is no option {option}"))
            .hint(format!("it has {}", count(offer.ways.len(), "option")))
    })
}

/// Fails if an option was used where it means nothing.
fn only(given: &[String], option: &str, what: &str) -> Result<(), Failure> {
    if given.is_empty() {
        Ok(())
    } else {
        Err(Failure::usage(format!("{option} is for {what}")))
    }
}

fn variable(text: &str) -> Result<(String, Value), Failure> {
    let (name, value) = match text.split_once('=') {
        Some((name, value)) => (name, Value::new(value)),
        None => (text, Value::variable(text)),
    };
    let usable = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if name.is_empty()
        || !name.chars().all(usable)
        || name.starts_with(|c: char| c.is_ascii_digit())
    {
        return Err(Failure::usage("--env needs NAME or NAME=VALUE"));
    }
    Ok((name.to_string(), value))
}

fn header(text: &str) -> Result<(String, Value), Failure> {
    let parts = text.split_once(':');
    let (name, value) = parts.ok_or_else(|| Failure::usage("--header needs \"Name: value\""))?;
    let usable = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if name.is_empty() || !name.chars().all(usable) || value.contains(char::is_control) {
        return Err(Failure::usage("--header needs \"Name: value\""));
    }
    Ok((name.to_string(), Value::new(value.trim())))
}
