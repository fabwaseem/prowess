// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Everything the window can ask for. No decision about skills is made here:
//! each call goes to the engine, the same one the command line uses.

use crate::discover::Shelves;
use crate::link::Linked;
use crate::look::Seen;
use crate::plugins::PluginShelves;
use crate::server_shelf::ServerShelves;
use crate::servers::ServerPlanView;
use crate::view::{
    AgentRow, Change, Condition, Offer, Overview, PlanView, Request, SkillRow, Source, Wish,
};
use prowess_agents::{Agent, Evidence, OwnAgent, detect, find};
use prowess_core::FileSet;
use prowess_engine::{
    Catalog, Copies, Engine, EngineError, Plan, PluginPlan, ScopeContext, Selection, ServerPlan,
    SetPlan, SetupPlan, SharePlan, TargetState, TrialPlan, WantedServers,
};
use prowess_source::{Candidate, Origin, SourceSpec, Stop};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub(crate) const RESULTS: usize = 60;

pub struct Desk {
    pub(crate) engine: Engine,
    /// Ends what is being downloaded.
    pub(crate) stop: Stop,
    state: Mutex<State>,
    /// Held while skills are being changed.
    changing: Mutex<()>,
    /// Held while the list of all skills is fetched.
    pub(crate) fetching: Mutex<()>,
    /// The same for the list of all servers.
    pub(crate) fetching_servers: Mutex<()>,
}

#[derive(Default)]
pub(crate) struct State {
    pub project: Option<PathBuf>,
    pub last_id: u32,
    /// At most one, and only until it is applied or replaced. It keeps the
    /// place it was made for, in case another project is opened meanwhile.
    pub pending: Option<(u32, Plan, ScopeContext)>,
    /// Servers that are installed with it.
    pub wanted_servers: Vec<ServerPlan>,
    /// The same for a change to servers.
    pub pending_servers: Vec<(u32, ServerPlan, ScopeContext)>,
    /// A server that would be started to try it.
    pub pending_trial: Option<(u32, TrialPlan)>,
    /// What would be sent to a model.
    pub pending_question: Option<(u32, prowess_engine::Question)>,
    /// The same for trying whether a skill starts.
    pub pending_test: Option<(u32, prowess_engine::SkillTest)>,
    /// The server of the MCP registry that was looked at last.
    pub offers: Vec<prowess_servers::Offer>,
    pub pending_plugins: Vec<(u32, PluginPlan, ScopeContext)>,
    pub pending_set: Option<(u32, SetPlan, ScopeContext)>,
    /// What a link named, until the window takes it.
    pub link: Option<Linked>,
    pub pending_setup: Option<(u32, SetupPlan)>,
    pub pending_guide: Option<(u32, SharePlan, ScopeContext)>,
    /// Every plugin that can be installed, once somebody looked.
    pub plugin_shelves: Option<Arc<PluginShelves>>,
    /// The files of the skill that was looked at last.
    pub inspected: Option<FileSet>,
    pub seen: Seen,
    /// Every skill there is, once Discover was opened.
    pub shelves: Option<Arc<Shelves>>,
    /// The same for MCP servers.
    pub server_shelves: Option<Arc<ServerShelves>>,
    /// Folders the user has chosen since the start, as sources.
    pub folders: BTreeSet<String>,
}

pub(crate) type Answer<T> = Result<T, String>;

/// The message, and what to do about it if that is known.
pub(crate) fn say(error: impl Into<EngineError>) -> String {
    let error = error.into();
    match error.hint() {
        // Hints name commands, which would confuse someone in a window.
        Some(hint) if !hint.contains('`') => format!("{error}. {hint}"),
        _ => error.to_string(),
    }
}

impl Desk {
    pub fn new(mut engine: Engine) -> Self {
        engine.remember_folders();
        let stop = Stop::default();
        engine.stop_with(stop.clone());
        Self {
            engine,
            stop,
            state: Mutex::default(),
            changing: Mutex::default(),
            fetching: Mutex::default(),
            fetching_servers: Mutex::default(),
        }
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        // A panic elsewhere leaves nothing half done in here.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for a change that is under way and keeps others from starting.
    pub(crate) fn no_changes(&self) -> MutexGuard<'_, ()> {
        self.changing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn context(&self) -> Answer<ScopeContext> {
        let project = self.state().project.clone();
        let context = match project {
            Some(root) => self.engine.project(&root).map_err(say)?,
            None => self.engine.user(),
        };
        self.engine.recover(&context).map_err(say)?;
        Ok(context)
    }

    pub fn open(&self, project: Option<PathBuf>) -> Answer<()> {
        if let Some(root) = &project {
            self.engine.project(root).map_err(say)?;
            self.remember(root)?;
        }
        let mut state = self.state();
        state.project = project;
        state.pending = None;
        state.pending_servers.clear();
        state.pending_trial = None;
        state.pending_plugins.clear();
        state.pending_set = None;
        state.pending_guide = None;
        state.pending_setup = None;
        Ok(())
    }

    pub fn overview(&self) -> Answer<Overview> {
        let context = self.context()?;
        let inventory = context.inventory().map_err(say)?;
        let lock = context.lockfile().map_err(say)?;
        let mut conditions: BTreeMap<String, Condition> = BTreeMap::new();
        for target in self.engine.status(&context).map_err(say)? {
            let condition = match target.state {
                TargetState::Ok => continue,
                TargetState::Missing => Condition::Missing,
                TargetState::Edited | TargetState::Link | TargetState::Unreadable => {
                    Condition::Edited
                }
            };
            conditions.entry(target.name).or_insert(condition);
        }
        let mut skills: Vec<SkillRow> = Vec::new();
        for skill in &inventory.installed {
            let entry = &skill.entry;
            let condition = if entry.disabled.is_empty() {
                conditions.get(&entry.name).copied()
            } else {
                Some(Condition::Disabled)
            };
            let reasons = lock.reasons(&entry.name).into_iter();
            skills.push(SkillRow {
                name: entry.name.clone(),
                source: Some(entry.source.clone()),
                version: SkillRow::version_of(entry),
                condition: condition.unwrap_or(Condition::Fine),
                visible_to: skill.visible_to.iter().map(ToString::to_string).collect(),
                doubled: false,
                needed_by: reasons.filter_map(|mut r| r.path.pop()).collect(),
            });
        }
        let mut others: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for skill in &inventory.unmanaged {
            others.entry(&skill.name).or_default().push(&skill.dir);
        }
        // A link shows the same files, so it is no second copy.
        let copies = inventory.unmanaged.iter().filter(|skill| !skill.link);
        let copies: BTreeSet<&str> = copies.map(|skill| skill.name.as_str()).collect();
        let detections = detect(self.engine.environment());
        for (name, dirs) in others {
            let reads = |agent: &Agent| agent.dirs(context.scope).iter().any(|d| dirs.contains(d));
            let agents = detections.iter().map(|detection| detection.agent);
            let agents = agents.filter(|agent| reads(agent)).map(|a| a.id.into());
            // The name is what a row goes by, so there is only one for each.
            if let Some(known) = skills.iter_mut().find(|skill| skill.name == name) {
                known.doubled = copies.contains(name);
                known.visible_to.extend(agents);
                known.visible_to.sort();
                known.visible_to.dedup();
                continue;
            }
            skills.push(SkillRow {
                name: name.into(),
                source: None,
                version: None,
                condition: Condition::Unmanaged,
                visible_to: agents.collect(),
                doubled: false,
                needed_by: Vec::new(),
            });
        }
        skills.sort_by(|a, b| a.name.cmp(&b.name));
        let defaults = self.engine.agents_for(&context).map_err(say)?;
        let chosen = |id: &str| defaults.iter().any(|agent| agent.id == id);
        let agent = |detection: &prowess_agents::Detection| AgentRow {
            id: detection.agent.id.into(),
            name: detection.agent.name.into(),
            // One that the user has turned on is there, wherever it may be.
            found: detection.found() || chosen(detection.agent.id),
            tested: detection.agent.evidence == Evidence::Tested,
            own: detection.agent.evidence == Evidence::Own,
            program: detection.executable.as_deref().map(display),
            settings: detection.config.as_deref().map(display),
            folders: strings(detection.agent.dirs(context.scope)),
        };
        Ok(Overview {
            project: self.state().project.as_deref().map(display),
            agents: detections.iter().map(agent).collect(),
            default_agents: defaults.iter().map(|agent| agent.id.into()).collect(),
            skills,
            history: context
                .history()
                .map_err(say)?
                .iter()
                .map(Change::from)
                .collect(),
            suggestions: {
                let waiting = self.engine.suggestions().map_err(say)?;
                waiting.into_iter().map(Wish::from).collect()
            },
        })
    }

    /// Whom to install for from now on. None means those on this computer.
    pub fn keep_link(&self, linked: Linked) {
        self.state().link = Some(linked);
    }

    pub fn take_link(&self) -> Option<Linked> {
        self.state().link.take()
    }

    /// Describes a program that Prowess does not know.
    pub fn add_own_agent(&self, own: OwnAgent) -> Answer<()> {
        let _changing = self.no_changes();
        self.engine.add_own_agent(own).map(|_| ()).map_err(say)
    }

    pub fn remove_own_agent(&self, id: &str) -> Answer<()> {
        let _changing = self.no_changes();
        self.engine.remove_own_agent(id).map_err(say)
    }

    pub fn choose_agents(&self, ids: &[String]) -> Answer<()> {
        self.engine.choose_agents(&known(ids)?).map_err(say)
    }

    pub(crate) fn catalog(&self) -> Answer<Catalog> {
        Catalog::open(&self.engine.catalog_path()).map_err(say)
    }

    pub fn sources(&self) -> Answer<Vec<Source>> {
        let sources = self.catalog()?.sources().map_err(say)?;
        Ok(sources.into_iter().map(Source::from).collect())
    }

    /// Lists what a source has, and remembers it for the search.
    pub fn look_at(&self, source: &str) -> Answer<Vec<Offer>> {
        self.stoppable(|| self.look_at_all(source))
    }

    /// The window says it in its own words.
    pub(crate) fn stoppable<T>(&self, work: impl FnOnce() -> Answer<T>) -> Answer<T> {
        self.stop
            .watch(work)
            .unwrap_or_else(|| Err("stopped".into()))
    }

    fn look_at_all(&self, source: &str) -> Answer<Vec<Offer>> {
        let mut spec = remote(source)?;
        spec.skill = None;
        let id = spec.origin.id();
        let fetched = self.engine.fetch(&spec, Path::new("")).map_err(say)?;
        let offered = fetched.offered();
        if offered.is_empty() {
            return Err(say(EngineError::NoSkills(id)));
        }
        let revision = fetched.revision().unwrap_or_default();
        self.catalog()?.put(&id, revision, &offered).map_err(say)?;
        Ok(offers(&id, &offered))
    }

    pub fn forget_source(&self, source: &str) -> Answer<()> {
        self.catalog()?.remove(source).map_err(say)
    }

    /// Works out what would happen. Nothing changes until `apply`.
    pub fn plan(&self, request: Request) -> Answer<PlanView> {
        self.stoppable(|| self.work_out(request))
    }

    fn work_out(&self, request: Request) -> Answer<PlanView> {
        let context = self.context()?;
        let engine = &self.engine;
        let mut servers = WantedServers::default();
        let plan = match request {
            Request::Install {
                source,
                skills,
                agents,
            } => {
                let spec = self.spec(&source)?;
                let agents = if agents.is_empty() {
                    engine.agents_for(&context).map_err(say)?
                } else {
                    known(&agents)?
                };
                let fetched = engine.fetch(&spec, &context.base).map_err(say)?;
                let chosen = fetched.select(&Selection::Named(skills)).map_err(say)?;
                engine.plan_install(&context, &fetched, &chosen, &agents, false)
            }
            Request::Update { names } => {
                let checks = engine.check_updates(&context, &names).map_err(say)?;
                let failed = checks.iter().find_map(|check| match &check.state {
                    prowess_engine::UpdateState::Failed { error } => Some((&check.name, error)),
                    _ => None,
                });
                if let Some((name, error)) = failed {
                    return Err(format!("could not check {name}: {error}"));
                }
                engine.plan_update(&context, &checks, false)
            }
            Request::Extend { names, agents } => {
                let found = engine.plan_give(&context, &names, &known(&agents)?);
                found.map(|(plan, left_out)| {
                    servers.left_out = left_out;
                    plan
                })
            }
            Request::Migrate { from, to } => {
                let agents = known(&[from, to])?;
                let found = engine.plan_migration(&context, agents[0], agents[1]);
                found.map(|found| {
                    servers.plans = found.servers;
                    servers.left_out = found.left_out;
                    if !found.plugins.is_empty() {
                        let names = found.plugins.join(", ");
                        let line = format!("Plugins stay with {}: {names}", agents[0].name);
                        servers.left_out.push(line);
                    }
                    found.skills
                })
            }
            Request::Sync { prune } => {
                let manifest = context.manifest().map_err(say)?;
                let manifest = manifest.ok_or("this project has no prowess.toml")?;
                servers = engine
                    .plan_wanted_servers(&context, &manifest, prune)
                    .map_err(say)?;
                engine.plan_sync(&context, &manifest, prune, false)
            }
            Request::Adopt { names } => engine.plan_adopt(&context, &names, false, false),
            Request::Remove { names } => {
                // One row in the window is every copy there is.
                engine.plan_remove(&context, &names, Copies::All, false)
            }
            Request::Enable { names } => engine.plan_enable(&context, &names, false),
            Request::Disable { names } => engine.plan_disable(&context, &names, false),
            Request::Undo => engine.plan_rollback(&context, None, false),
        }
        .map_err(say)?;
        let related = self.servers_with(&context, &plan)?;
        let mut state = self.state();
        state.last_id += 1;
        let mut view = PlanView::new(state.last_id, &plan);
        view.related = related;
        view.skipped.extend(servers.left_out);
        for server in &servers.plans {
            let mut server = ServerPlanView::new(view.id, server);
            // Like the folders of the skills next to it.
            for step in &mut server.steps {
                let inside = step.path.strip_prefix(&display(&context.base));
                let inside =
                    inside.map(|path| path.trim_start_matches(['/', '\\']).replace('\\', "/"));
                step.path = inside.unwrap_or(std::mem::take(&mut step.path));
            }
            view.refused.extend(server.refused.clone());
            view.critical
                .extend(server.critical.then(|| server.name.clone()));
            view.servers.push(server);
        }
        state.wanted_servers = servers.plans;
        state.pending = Some((state.last_id, plan, context));
        Ok(view)
    }

    /// `also` are servers to remove as well.
    pub fn apply(&self, id: u32, allow_critical: bool, also: &[String]) -> Answer<()> {
        let mut state = self.state();
        let pending = state.pending.take_if(|(pending, ..)| *pending == id);
        let (_, plan, context) = pending.ok_or("this plan is no longer current; make a new one")?;
        let servers = std::mem::take(&mut state.wanted_servers);
        drop(state);
        let _changing = self.no_changes();
        if !also.is_empty() {
            let done = self.engine.remove_together(&context, Some(plan), also);
            return done.map(drop).map_err(say);
        }
        if !servers.is_empty() {
            let done = self
                .engine
                .install_together(&context, Some(plan), &servers, allow_critical);
            return done.map(drop).map_err(say);
        }
        let undoes = plan.undoes();
        plan.apply(&context, allow_critical).map_err(say)?;
        match undoes {
            Some(change) => self
                .engine
                .put_back_servers(&context, change)
                .map_err(|error| format!("The skills are back, but not a server: {}", say(error))),
            None => Ok(()),
        }
    }

    pub fn discard(&self) {
        let mut state = self.state();
        state.pending = None;
        state.pending_servers.clear();
        state.pending_plugins.clear();
        state.pending_set = None;
        state.pending_guide = None;
        state.pending_setup = None;
    }
}

/// The plan with this number, which can be used only once.
pub(crate) fn take<P>(
    pending: &mut Vec<(u32, P, ScopeContext)>,
    id: u32,
) -> Answer<(P, ScopeContext)> {
    let at = pending.iter().position(|(number, ..)| *number == id);
    let at = at.ok_or("this plan is no longer current; make a new one")?;
    let (_, plan, context) = pending.swap_remove(at);
    Ok((plan, context))
}

pub(crate) fn display(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).into()
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

pub(crate) fn known(ids: &[String]) -> Answer<Vec<&'static Agent>> {
    let agents: Option<Vec<_>> = ids.iter().map(|id| find(id)).collect();
    agents.ok_or_else(|| "one of the agents is not supported".into())
}

pub(crate) fn offers(source: &str, offered: &[&Candidate]) -> Vec<Offer> {
    let offer = |candidate: &&Candidate| {
        Some(Offer {
            name: candidate.name()?.into(),
            description: candidate.description()?.into(),
            source: source.into(),
            path: candidate.path.clone(),
        })
    };
    offered.iter().filter_map(offer).collect()
}

/// The window can be given only addresses, never folders on this computer.
pub(crate) fn remote(source: &str) -> Answer<SourceSpec> {
    // The catalogue writes other git servers as `git:<url>`.
    let source = source.strip_prefix("git:").unwrap_or(source);
    let spec = SourceSpec::parse(source).map_err(say)?;
    if matches!(spec.origin, Origin::Local(_)) {
        return Err("folders can only be installed from the command line".into());
    }
    Ok(spec)
}
