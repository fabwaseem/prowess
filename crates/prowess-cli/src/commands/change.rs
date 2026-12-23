// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Commands that change skills. All follow the same path: plan, show, ask,
//! apply.

use super::App;
use crate::args::{ChangeArgs, InstallArgs};
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, CYAN, DIM, GREEN, RED, YELLOW, clean, count, paint, path, severity};
use prowess_agents::{Agent, find};
use prowess_audit::{Finding, Severity};
use prowess_core::IssueLevel;
use prowess_engine::{
    Action, Copies, EngineError, Fetched, Plan, PlanItem, Problem, ProblemKind, ScopeContext,
    Selection, ServerPlan, UpdateState,
};
use prowess_source::SourceSpec;
use serde_json::json;

/// The MCP servers that change together with the skills.
#[derive(Clone, Copy)]
pub enum Also<'a> {
    Remove(&'a [String]),
    Install(&'a [ServerPlan]),
}

impl App<'_> {
    pub fn install(&self, args: InstallArgs) -> Result<Outcome, Failure> {
        if args.recursive {
            return self.in_projects(|context| self.install_project(context, &args));
        }
        let context = self.scope(args.change.scope.global)?;
        let Some(source) = &args.source else {
            return self.install_project(&context, &args);
        };

        let spec = SourceSpec::parse(source)?;
        let mut names = args.skills;
        names.extend(spec.skill.clone());
        let agents = self.choose_agents(&args.agent, &context)?;
        let named = agents.iter().filter(|_| !args.agent.is_empty());
        if let Some(agent) = named.copied().find(|agent| !agent.takes_skills()) {
            return Err(EngineError::NoSkillFolder(agent.name).into());
        }
        self.ui.progress(format!("Fetching {}…", clean(source)));
        let fetched = self.engine.fetch(&spec, &self.cwd)?;
        let selection = match (args.all, names.is_empty()) {
            (true, false) => return Err(Failure::usage("--all does not go with a skill name")),
            (true, true) => Selection::All,
            (false, false) => Selection::Named(names),
            (false, true) => Selection::Only,
        };
        let chosen = match fetched.select(&selection) {
            Err(EngineError::ChoiceNeeded { .. }) if self.ui.interactive() => {
                fetched.select(&self.ask_which(&fetched)?)?
            }
            other => other?,
        };
        if args.all {
            let left_out = fetched
                .offered()
                .iter()
                .filter(|c| c.parsed.is_err())
                .count();
            if left_out > 0 {
                let what = count(left_out, "broken skill");
                self.ui
                    .warn(format!("left out {what}; `prowess inspect` shows why"));
            }
        }
        let plan =
            self.engine
                .plan_install(&context, &fetched, &chosen, &agents, args.change.force)?;
        self.carry_out(
            &context,
            plan,
            &args.change,
            args.change.yes,
            args.allow_critical,
        )
    }

    pub fn choose_agents(
        &self,
        wanted: &[String],
        context: &ScopeContext,
    ) -> Result<Vec<&'static Agent>, Failure> {
        if wanted.is_empty() {
            return Ok(self.engine.agents_for(context)?);
        }
        wanted
            .iter()
            .map(|id| {
                find(id).ok_or_else(|| {
                    Failure::usage(format!("`{id}` is not a supported agent"))
                        .hint("`prowess agents` lists them")
                })
            })
            .collect()
    }

    fn ask_which(&self, fetched: &Fetched) -> Result<Selection, Failure> {
        let names: Vec<&str> = fetched.offered().iter().filter_map(|c| c.name()).collect();
        for (index, name) in names.iter().enumerate() {
            self.ui.data(format!("{:>4}  {}", index + 1, clean(name)));
        }
        let answer = self.ui.ask("Which ones? Numbers or names, or `all`:")?;
        if answer.eq_ignore_ascii_case("all") {
            return Ok(Selection::All);
        }
        let words = answer.split([',', ' ']).filter(|word| !word.is_empty());
        let chosen: Vec<String> = words
            .map(|word| match word.parse::<usize>() {
                Ok(number) => names
                    .get(number.wrapping_sub(1))
                    .map(ToString::to_string)
                    .ok_or_else(|| Failure::usage(format!("there is no number {number}"))),
                Err(_) => Ok(word.to_string()),
            })
            .collect::<Result<_, _>>()?;
        if chosen.is_empty() {
            return Err(Failure::new("declined", "nothing was chosen").exit(exit::APPROVAL));
        }
        Ok(Selection::Named(chosen))
    }

    pub fn adopt(
        &self,
        names: &[String],
        args: &ChangeArgs,
        deep: bool,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(args.scope.global)?;
        self.ui.progress("Comparing with the original sources…");
        let plan = self.engine.plan_adopt(&context, names, args.force, deep)?;
        let differs = |problem: &Problem| problem.kind == ProblemKind::Differs;
        if !deep && plan.skipped.iter().any(differs) {
            self.ui
                .warn("--deep looks further back for older versions, which can take minutes");
        }
        let exit = self.report_skipped(&plan, "replaces these with the newest version");
        let mut outcome = self.carry_out(&context, plan, args, args.yes, allow_critical)?;
        if outcome.data["applied"] == true {
            self.ui.say(
                "From now on, update these with prowess, not with the tool that installed them.",
            );
        }
        outcome.exit = outcome.exit.max(exit);
        Ok(outcome)
    }

    /// Lists what a plan leaves alone and returns the exit code for it.
    fn report_skipped(&self, plan: &Plan, force_does: &str) -> u8 {
        for problem in &plan.skipped {
            self.ui
                .warn(format!("skipped: {}", clean(&problem.to_string())));
        }
        if plan.skipped.iter().any(|problem| problem.kind.can_force()) {
            self.ui
                .warn(format!("--force {force_does}, keeping a backup"));
        }
        let failed = |problem: &Problem| problem.kind == ProblemKind::SourceFailed;
        match plan.skipped.as_slice() {
            [] => 0,
            skipped if skipped.iter().any(failed) => exit::FAILED,
            _ => exit::DRIFT,
        }
    }

    pub fn remove(
        &self,
        names: &[String],
        all: bool,
        with_servers: bool,
        args: &ChangeArgs,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(args.scope.global)?;
        let copies = if all { Copies::All } else { Copies::Managed };
        let plan = self
            .engine
            .plan_remove(&context, names, copies, args.force)
            .map_err(|error| match error {
                EngineError::NotInstalled(name) if !all => {
                    Failure::from(EngineError::NotInstalled(name))
                        .hint("if another tool put it there, use --all-copies")
                }
                other => other.into(),
            })?;
        let removed = plan.items.iter().filter(|i| i.action == Action::Remove);
        let removed = removed.map(|item| item.name.as_str()).collect();
        let mut servers = Vec::new();
        for found in self.engine.servers_with(&context, &removed)? {
            let server = found.relation.server;
            let name = paint(BOLD, clean(&server));
            if !with_servers {
                self.ui.say(format!(
                    "The MCP server {name} goes with {}. Remove it too with --with-servers.",
                    clean(&found.relation.skill)
                ));
            } else if found.needed_by.is_empty() {
                let agents = found.agents.join(", ");
                self.ui
                    .say(format!("Remove the MCP server {name} from {agents}"));
                servers.push(server);
            } else {
                self.ui.warn(format!(
                    "the MCP server {name} stays, because {} needs it",
                    clean(&found.needed_by.join(", "))
                ));
            }
        }
        self.carry_out_with(
            &context,
            plan,
            Also::Remove(&servers),
            args,
            args.yes,
            false,
        )
    }

    pub fn disable(&self, names: &[String], args: &ChangeArgs) -> Result<Outcome, Failure> {
        let context = self.scope(args.scope.global)?;
        let plan = self.engine.plan_disable(&context, names, args.force)?;
        self.carry_out(&context, plan, args, args.yes, false)
    }

    pub fn enable(
        &self,
        names: &[String],
        args: &ChangeArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(args.scope.global)?;
        let plan = self.engine.plan_enable(&context, names, args.force)?;
        self.carry_out(&context, plan, args, args.yes, allow_critical)
    }

    pub fn rollback(&self, id: Option<u64>, args: &ChangeArgs) -> Result<Outcome, Failure> {
        let context = self.scope(args.scope.global)?;
        let plan = self.engine.plan_rollback(&context, id, args.force)?;
        if let Some(change) = plan.undoes() {
            for server in self.engine.servers_of(&context, change)? {
                let name = paint(BOLD, clean(&server.name));
                self.ui
                    .say(format!("The MCP server {name} comes back too."));
            }
        }
        self.carry_out(&context, plan, args, args.yes, false)
    }

    pub fn update(
        &self,
        names: &[String],
        args: &ChangeArgs,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let context = self.scope(args.scope.global)?;
        self.ui.progress("Checking sources…");
        let checks = self.engine.check_updates(&context, names)?;
        let mut failed = false;
        for check in &checks {
            match &check.state {
                UpdateState::Failed { error } => {
                    failed = true;
                    self.ui.warn(format!(
                        "could not check `{}`: {}",
                        check.name,
                        clean(error)
                    ));
                }
                UpdateState::Pinned { newer: Some(newer) } => self.ui.say(format!(
                    "`{}` stays at its fixed version; {newer} exists. Install {}@{newer} to move.",
                    check.name,
                    clean(&check.source)
                )),
                _ => {}
            }
        }
        let plan = self.engine.plan_update(&context, &checks, args.force)?;
        let skipped = self.report_skipped(&plan, "updates these too");
        let mut outcome = self.carry_out(&context, plan, args, args.yes, allow_critical)?;
        outcome.data["checks"] = json!(checks);
        if failed {
            outcome.exit = exit::FAILED;
        } else if skipped != 0 {
            outcome.exit = skipped;
        }
        Ok(outcome)
    }

    pub fn carry_out(
        &self,
        context: &ScopeContext,
        plan: Plan,
        args: &ChangeArgs,
        approved: bool,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let also = Also::Remove(&[]);
        self.carry_out_with(context, plan, also, args, approved, allow_critical)
    }

    pub fn carry_out_with(
        &self,
        context: &ScopeContext,
        plan: Plan,
        also: Also<'_>,
        args: &ChangeArgs,
        approved: bool,
        allow_critical: bool,
    ) -> Result<Outcome, Failure> {
        let servers = match also {
            Also::Install(plans) => plans,
            Also::Remove(_) => &[],
        };
        let data = |plan: &Plan, id: Option<u64>, applied: bool| json!({ "plan": plan, "servers": servers, "change": id, "applied": applied });
        if plan.is_empty() && servers.is_empty() {
            self.ui.say("Nothing to do.");
            return Outcome::ok(data(&plan, None, false));
        }
        if !plan.is_empty() {
            self.show(context, &plan);
        }
        for server in servers {
            self.show_server_plan(server);
        }
        let mut refused = plan.refused();
        refused.extend(servers.iter().flat_map(ServerPlan::refused));
        if args.dry_run || refused.is_empty() {
            self.show_violations(&plan.violations);
            for server in servers {
                self.show_violations(&server.violations);
            }
        }
        let mut critical = plan.critical();
        let dangerous = servers.iter().filter(|server| server.is_critical());
        critical.extend(dangerous.map(|server| server.name.clone()));
        if args.dry_run {
            self.ui.say("Dry run: nothing was changed.");
            let fine = refused.is_empty() && (critical.is_empty() || allow_critical);
            let exit = if fine { 0 } else { exit::BLOCKED };
            return Outcome::with(data(&plan, None, false), exit);
        }
        if !allow_critical && !critical.is_empty() {
            return Err(EngineError::Blocked(critical).into());
        }
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused).into());
        }
        self.ui.confirm("Go ahead?", approved)?;
        let mut data = data(&plan, None, true);
        let undoes = plan.undoes();
        let id = match also {
            Also::Remove([]) => Some(plan.apply(context, allow_critical)?),
            Also::Remove(names) => self.engine.remove_together(context, Some(plan), names)?,
            Also::Install(plans) => {
                self.engine
                    .install_together(context, Some(plan), plans, allow_critical)?
            }
        };
        data["change"] = json!(id);
        if let Some(change) = undoes {
            self.engine.put_back_servers(context, change)?;
        }
        let undo = match (id, servers.len()) {
            (Some(_), _) => format!("Undo with `prowess rollback{}`.", global_flag(context)),
            (None, 1) => "Undo with `prowess server undo`.".into(),
            (None, _) => "`prowess server undo` takes them back one at a time.".into(),
        };
        self.ui
            .say(format!("{} {}", paint(GREEN, "Done."), paint(DIM, undo)));
        Outcome::ok(data)
    }

    pub fn show(&self, context: &ScopeContext, plan: &Plan) {
        for item in &plan.items {
            if item.action == Action::Unchanged && !self.ui.verbose {
                continue;
            }
            self.show_item(item, &plan.needed_by(&item.name));
        }
        self.ui
            .say(paint(DIM, format!("in {}", path(&context.base))));
    }

    fn show_item(&self, item: &PlanItem, needed_by: &[String]) {
        let (style, verb) = match item.action {
            Action::Install => (GREEN, "install"),
            Action::Update => (CYAN, "update"),
            Action::Repair => (CYAN, "complete"),
            Action::Unchanged => (DIM, "keep"),
            Action::Remove => (RED, "remove"),
            Action::Disable => (YELLOW, "disable"),
            Action::Enable => (GREEN, "enable"),
            Action::Restore if item.after.is_none() => (RED, "remove"),
            Action::Restore => (YELLOW, "restore"),
        };
        let mut line = format!("{} {}", paint(style, verb), paint(BOLD, &item.name));
        let version = |entry: &Option<prowess_engine::LockEntry>| {
            let entry = entry.as_ref()?;
            let revision = entry.revision.as_deref().map(|r| r[..7].to_string());
            entry.version.as_deref().map(clean).or(revision)
        };
        match (version(&item.before), version(&item.after)) {
            (Some(old), Some(new)) if old != new => line += &format!(" {old} → {new}"),
            (_, Some(new)) => line += &format!(" {new}"),
            _ => {}
        }
        if let Some(entry) = item.after.as_ref().or(item.before.as_ref()) {
            line += &paint(DIM, format!(" from {}", clean(&entry.source))).to_string();
        }
        self.ui.say(line);

        let is_new = item.action == Action::Install;
        if is_new && item.after.as_ref().is_some_and(|entry| entry.dependency) {
            self.ui
                .say(format!("    needed by {}", clean(&needed_by.join(", "))));
        }
        if let (Action::Install | Action::Repair | Action::Enable, Some(entry)) =
            (item.action, &item.after)
        {
            self.ui.say(format!("    for {}", entry.agents.join(", ")));
        }
        for target in &item.targets {
            let note = if target.writes {
                ""
            } else {
                " (already there)"
            };
            self.ui
                .say(format!("    {}/{}{note}", target.dir, item.name));
        }
        if item.action == Action::Update {
            self.show_files(item);
            for title in self.engine.news(item) {
                self.ui.say(format!("    new: {}", clean(&title)));
            }
        }
        for issue in item
            .issues
            .iter()
            .filter(|i| self.ui.verbose || i.level == IssueLevel::Error)
        {
            self.ui.say(format!(
                "    {} {}",
                paint(YELLOW, "note:"),
                clean(&issue.message)
            ));
        }
        self.show_findings(item);
    }

    fn show_files(&self, item: &PlanItem) {
        let files = &item.files;
        let groups = [
            (GREEN, '+', &files.added),
            (YELLOW, '~', &files.changed),
            (RED, '-', &files.removed),
        ];
        for (style, mark, paths) in groups {
            let shown = if self.ui.verbose { paths.len() } else { 10 };
            for file in paths.iter().take(shown) {
                self.ui.say(format!(
                    "    {}",
                    paint(style, format!("{mark} {}", clean(file)))
                ));
            }
            if paths.len() > shown {
                self.ui
                    .say(format!("    {mark} and {} more", paths.len() - shown));
            }
        }
    }

    fn show_findings(&self, item: &PlanItem) {
        // In an update, what was accepted before is not news.
        let news = match item.action {
            Action::Update => &item.findings[..item.new_findings],
            Action::Unchanged => &[],
            _ => &item.findings[..],
        };
        let wanted = |f: &&Finding| self.ui.verbose || f.severity >= Severity::Medium;
        for finding in news
            .iter()
            .filter(wanted)
            .take(if self.ui.verbose { usize::MAX } else { 5 })
        {
            self.ui.say(format!("    {}", finding_line(finding)));
        }
        let hidden = news.len() - news.iter().filter(wanted).count().min(5);
        if hidden > 0 && !self.ui.verbose {
            self.ui.say(paint(
                DIM,
                format!("    {} more; --verbose shows all", count(hidden, "finding")),
            ));
        }
    }
}

pub fn finding_line(finding: &Finding) -> String {
    let line = finding
        .line
        .map(|line| format!(":{line}"))
        .unwrap_or_default();
    format!(
        "{} {} {}",
        severity(finding.severity),
        finding.title,
        paint(DIM, format!("{}{line}", clean(&finding.file)))
    )
}

pub fn global_flag(context: &ScopeContext) -> &'static str {
    match context.scope {
        prowess_agents::Scope::User => " --global",
        prowess_agents::Scope::Project => "",
    }
}
