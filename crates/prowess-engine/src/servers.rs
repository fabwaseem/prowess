// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! MCP servers in the agents' own files. Prowess keeps no list of its own:
//! what the agents have is what there is.
//!
//! Each file is replaced in one step. A change to several files is undone if
//! one of them fails. If the computer stops in between, some agents have the
//! server and others do not, which `server list` shows.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::{private, write_as};
use crate::policy::Violation;
use prowess_agents::{Agent, Scope};
use prowess_audit::Severity;
use prowess_servers::{
    Entry, File, Finding, Link, Raw, ServerError, Store, check, is_server_name, store, stores,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Undoing needs the old entry, which may hold a password. So only a few are
/// kept, in files that only the user can read.
const KEEP: usize = 10;
const FILE_WAIT: Duration = Duration::from_secs(5);
/// Programs that use such locks renew them. An older one was left behind.
const LOCK_AGE: Duration = Duration::from_secs(30);

/// One agent's copy of a server.
#[derive(Debug, Clone, Serialize)]
pub struct ServerCopy {
    pub agent: &'static str,
    pub scope: Scope,
    pub path: PathBuf,
    /// Kept by Claude Code for this project, but not shared with others.
    pub private: bool,
    #[serde(flatten)]
    pub entry: Entry,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Default, Serialize)]
pub struct ServerList {
    pub servers: Vec<ServerCopy>,
    /// Files that could not be read, and why.
    pub unreadable: Vec<(PathBuf, String)>,
}

#[derive(Debug, Clone)]
pub enum ServerAction {
    Put { link: Link, replace: bool },
    Remove,
    Enable,
    Disable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    Add,
    Replace,
    Remove,
    Enable,
    Disable,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerStep {
    /// More than one if they read the same file.
    pub agents: Vec<&'static str>,
    pub path: PathBuf,
    pub kind: StepKind,
    #[serde(skip)]
    place: Place,
    #[serde(skip)]
    before: Option<Raw>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Skipped {
    pub agent: &'static str,
    pub reason: String,
}

/// What would happen. Nothing has been written yet.
#[derive(Debug, Clone, Serialize)]
pub struct ServerPlan {
    pub name: String,
    /// What is added.
    pub link: Option<Link>,
    pub steps: Vec<ServerStep>,
    pub skipped: Vec<Skipped>,
    pub notes: Vec<String>,
    /// Environment variables that it needs and that are not set here. An
    /// agent may still know them.
    pub unset: Vec<String>,
    pub findings: Vec<Finding>,
    /// What a policy says about it.
    pub violations: Vec<Violation>,
    #[serde(skip)]
    action: ServerAction,
}

/// A change that can be undone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerRecord {
    pub id: u64,
    pub name: String,
    pub kind: StepKind,
    /// Seconds since 1970.
    pub time: u64,
    /// Agent identifiers.
    pub agents: Vec<String>,
    /// The change to skills that it was part of.
    #[serde(default)]
    pub with: Option<u64>,
}

/// On disk only. What is handed out has no old entries in it.
#[derive(Serialize, Deserialize)]
struct Kept {
    record: ServerRecord,
    changes: Vec<Change>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Change {
    place: Place,
    before: Option<Raw>,
    /// To see whether it was changed again: a checksum, not the entry.
    after: Option<String>,
}

/// Where a list of servers is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Place {
    pub path: PathBuf,
    store: String,
    /// The project that Claude Code keeps it for.
    private: Option<String>,
}

impl Place {
    fn store(&self) -> Result<&'static Store, EngineError> {
        store(&self.store).ok_or_else(|| EngineError::NoSuchServer(self.store.clone()))
    }

    pub fn is_private(&self) -> bool {
        self.private.is_some()
    }

    /// `None` if there is no list there. A missing file is an empty list.
    pub fn read(&self) -> Result<Option<File>, EngineError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error).at("read", &self.path),
        };
        let store = self.store()?;
        match &self.private {
            Some(project) => File::private(store, &text, project),
            None => File::read(store, &text).map(Some),
        }
        .map_err(|source| self.error(source))
    }

    fn error(&self, source: ServerError) -> EngineError {
        EngineError::ServerFile {
            path: self.path.clone(),
            source,
        }
    }

    /// Changes one server if it still is as `before` says, and returns what
    /// it is now.
    pub fn change(
        &self,
        name: &str,
        before: Option<&Raw>,
        edit: impl FnOnce(&File) -> Result<File, ServerError>,
        is_own: bool,
    ) -> Result<Option<Raw>, EngineError> {
        let _lock = self.store()?.has_lock().then(|| FileLock::take(&self.path));
        if let Some(Err(error)) = _lock {
            return Err(error);
        }
        let gone = || EngineError::Stale(self.path.display().to_string());
        let file = self.read()?.ok_or_else(gone)?;
        if file.raw(name).as_ref() != before {
            return Err(gone());
        }
        let new = edit(&file).map_err(|source| self.error(source))?;
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder).at("create", folder)?;
        }
        let permissions = match fs::metadata(&self.path) {
            Ok(known) => Some(known.permissions()),
            // The project's file is shared with others, the user's is not.
            Err(_) => private().filter(|_| is_own),
        };
        write_as(&self.path, new.text().as_bytes(), permissions)?;
        Ok(new.raw(name))
    }
}

/// The folder `<file>.lock`, which other programs respect as well.
struct FileLock(PathBuf);

impl FileLock {
    fn take(path: &Path) -> Result<Self, EngineError> {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".lock");
        let lock = path.with_file_name(name);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).at("create", folder)?;
        }
        let started = Instant::now();
        loop {
            match fs::create_dir(&lock) {
                Ok(()) => return Ok(Self(lock)),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    let made = fs::metadata(&lock).and_then(|meta| meta.modified());
                    let age = made.ok().and_then(|made| made.elapsed().ok());
                    if age.is_some_and(|age| age > LOCK_AGE) {
                        // If someone else was faster, the next try tells.
                        drop(fs::remove_dir(&lock));
                    } else if started.elapsed() > FILE_WAIT {
                        return Err(EngineError::FileBusy(path.to_path_buf()));
                    } else {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
                Err(error) => return Err(error).at("lock", &lock),
            }
        }
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        // Nothing can be done about it here, and it runs out.
        drop(fs::remove_dir(&self.0));
    }
}

/// Every list that an agent reads here, the one to write first.
fn places(context: &ScopeContext, store: &'static Store) -> Result<Vec<Place>, EngineError> {
    let place = |path| Place {
        path,
        store: store.agent.into(),
        private: None,
    };
    let own = store.user_file(&context.env);
    if context.scope == Scope::User {
        return Ok(vec![place(context.real(own)?)]);
    }
    let mut places = Vec::new();
    for file in store.project {
        places.push(place(context.skills_dir(file)?));
    }
    // Files that are there come first.
    places.sort_by_key(|place| !place.path.exists());
    if store.agent == "claude-code" {
        places.push(Place {
            private: Some(context.base.to_string_lossy().into_owned()),
            ..place(fs::canonicalize(&own).unwrap_or(own))
        });
    }
    Ok(places)
}

fn digest(raw: &Raw) -> String {
    let text = serde_json::to_string(raw).expect("an entry has only text as keys");
    prowess_core::sha256_hex(text.as_bytes())
}

impl Engine {
    /// The agents that can have servers here, and whether those can be turned
    /// off without removing them.
    pub fn server_agents(&self, context: &ScopeContext) -> Vec<(&'static str, bool)> {
        let takes = |store: &&Store| context.scope == Scope::User || !store.project.is_empty();
        let agent = |store: &Store| (store.agent, store.can_disable());
        stores().into_iter().filter(takes).map(agent).collect()
    }

    pub(crate) fn server_places(
        &self,
        context: &ScopeContext,
        agent: &str,
    ) -> Result<Vec<Place>, EngineError> {
        store(agent).map_or_else(|| Ok(Vec::new()), |store| places(context, store))
    }

    /// Changes that have one of these keys in them cannot be undone any more.
    pub(crate) fn forget_changes_with(
        &self,
        context: &ScopeContext,
        secret: &[&str],
    ) -> Result<(), EngineError> {
        for id in ids(context)? {
            let changes = kept(context, id)?.changes;
            let mut before = changes.iter().filter_map(|change| change.before.as_ref());
            if before.any(|raw| raw.has_text(secret)) {
                let path = record_path(context, id);
                fs::remove_file(&path).at("delete", &path)?;
            }
        }
        Ok(())
    }

    /// Every server of every agent. Starts none of them.
    pub fn servers(&self, context: &ScopeContext) -> ServerList {
        let mut list = ServerList::default();
        for store in stores() {
            let places = match places(context, store) {
                Ok(places) => places,
                Err(error) => {
                    list.unreadable
                        .push((context.base.clone(), error.to_string()));
                    continue;
                }
            };
            for place in places {
                let file = match place.read() {
                    Ok(file) => file,
                    Err(error) => {
                        let known = list.unreadable.iter().any(|(path, _)| *path == place.path);
                        if !known {
                            list.unreadable.push((place.path, error.to_string()));
                        }
                        continue;
                    }
                };
                for entry in file.iter().flat_map(File::entries) {
                    list.servers.push(ServerCopy {
                        agent: store.agent,
                        scope: context.scope,
                        path: place.path.clone(),
                        private: place.private.is_some(),
                        findings: check(&entry),
                        entry,
                    });
                }
            }
        }
        list.servers.sort_by(|a, b| a.entry.name.cmp(&b.entry.name));
        list
    }

    /// Works out which files change. For everything but adding, agents that
    /// do not have the server are left out without a word.
    pub fn plan_server(
        &self,
        context: &ScopeContext,
        name: &str,
        action: ServerAction,
        agents: &[&'static Agent],
    ) -> Result<ServerPlan, EngineError> {
        let is_new = matches!(action, ServerAction::Put { .. });
        if is_new && !is_server_name(name) {
            return Err(EngineError::BadServerName(name.into()));
        }
        let mut plan = ServerPlan {
            name: name.into(),
            link: None,
            steps: Vec::new(),
            skipped: Vec::new(),
            notes: Vec::new(),
            unset: Vec::new(),
            findings: Vec::new(),
            violations: Vec::new(),
            action,
        };
        let policies = context.policies()?;
        let mut known = false;
        // Whoever has fewer files to choose from decides first.
        let mut agents = agents.to_vec();
        agents.sort_by_key(|agent| store(agent.id).map_or(0, |store| store.project.len()));
        for agent in agents {
            let skip = |reason: String| Skipped {
                agent: agent.id,
                reason,
            };
            let Some(store) = store(agent.id) else {
                if is_new {
                    let reason = format!("Prowess does not manage the servers of {}", agent.name);
                    plan.skipped.push(skip(reason));
                }
                continue;
            };
            let mut places = places(context, store)?;
            if places.is_empty() {
                if is_new {
                    let reason = format!("{} has servers for the whole account only", agent.name);
                    plan.skipped.push(skip(reason));
                }
                continue;
            }
            if is_new {
                // A file that another chosen agent gets anyway is enough.
                let covered = plan.steps.iter_mut().find(|step| {
                    places.iter().any(|place| place.path == step.path)
                        && step.place.private.is_none()
                });
                if let Some(step) = covered {
                    step.agents.push(agent.id);
                    continue;
                }
                let mut has = Vec::new();
                for place in &places {
                    let file = place.read()?;
                    if file.is_some_and(|file| file.raw(name).is_some()) {
                        has.push(place.clone());
                    }
                }
                places = if has.is_empty() {
                    places[..1].to_vec()
                } else {
                    has
                };
            }
            for place in places {
                let Some(file) = place.read()? else { continue };
                let before = file.raw(name);
                known |= before.is_some();
                match step(&plan.action, &file, name, before.is_some()) {
                    Ok(None) => {}
                    Ok(Some(kind)) => {
                        if kind == StepKind::Enable {
                            let entry = file.entries().into_iter().find(|e| e.name == name);
                            if let Some(Ok(link)) = entry.as_ref().map(|entry| &entry.link) {
                                let findings = check(&Entry::of(name, link));
                                let new = policies.check_server(name, link, &findings);
                                plan.violations = new;
                            }
                        }
                        plan.add(agent.id, place, kind, before);
                    }
                    Err(reason) => plan.skipped.push(skip(reason)),
                }
            }
            if let ServerAction::Put { link, .. } = &plan.action {
                let uses = !link.variables().is_empty();
                let took = plan
                    .steps
                    .iter()
                    .any(|step| step.agents.contains(&agent.id));
                plan.notes.extend(
                    store
                        .warning(context.scope == Scope::Project)
                        .filter(|_| uses && took)
                        .map(String::from),
                );
            }
        }
        if !is_new && !known {
            return Err(EngineError::NoSuchServer(name.into()));
        }
        if let ServerAction::Put { link, .. } = &plan.action {
            plan.findings = check(&Entry::of(name, link));
            plan.violations = policies.check_server(name, link, &plan.findings);
            let shared = plan.steps.iter().any(|step| step.place.private.is_none());
            if shared && link.has_plain_key() && context.manifest()?.is_some() {
                let note = "It is not added to prowess.toml: that file is shared, and the server has a key in plain text";
                plan.notes.push(note.into());
            }
            let unset = |name: &&str| std::env::var_os(name).is_none();
            let unset = link.variables().into_iter().filter(unset);
            plan.unset = unset.map(String::from).collect();
            plan.link = Some(link.clone());
        }
        for step in &plan.steps {
            let stores = step.agents.iter().filter_map(|agent| store(agent));
            let notes = stores.filter_map(Store::afterwards).map(String::from);
            plan.notes.extend(notes);
        }
        if plan.steps.is_empty() && !plan.skipped.is_empty() {
            let reason = |skipped: Skipped| format!("{}: {}", skipped.agent, skipped.reason);
            let reasons = plan.skipped.into_iter().map(reason);
            return Err(EngineError::NoTakers(reasons.collect()));
        }
        Ok(plan)
    }

    /// Writes the files. Returns the number of the change, to undo it.
    pub fn apply_server(
        &self,
        context: &ScopeContext,
        plan: &ServerPlan,
        allow_critical: bool,
    ) -> Result<u64, EngineError> {
        self.apply_server_with(context, plan, allow_critical, None)
    }

    pub(crate) fn apply_server_with(
        &self,
        context: &ScopeContext,
        plan: &ServerPlan,
        allow_critical: bool,
        with: Option<u64>,
    ) -> Result<u64, EngineError> {
        plan.permit(allow_critical)?;
        let _guard = context.acquire()?;
        let name = plan.name.as_str();
        let steps = plan.steps.iter().map(|step| {
            let edit = move |file: &File| match (&plan.action, step.kind) {
                (ServerAction::Put { link, .. }, _) => file.put(name, link),
                (_, StepKind::Remove) => file.remove(name),
                (_, kind) => file.switch(name, kind == StepKind::Enable),
            };
            (&step.place, step.before.as_ref(), edit)
        });
        let changes = change_all(context, name, steps)?;
        let agents: BTreeSet<&str> = plan
            .steps
            .iter()
            .flat_map(|step| step.agents.clone())
            .collect();
        let record = ServerRecord {
            id: next_id(context)?,
            name: name.into(),
            kind: plan.steps.first().map_or(StepKind::Add, |step| step.kind),
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |time| time.as_secs()),
            agents: agents.into_iter().map(String::from).collect(),
            with,
        };
        let id = record.id;
        let switched = matches!(record.kind, StepKind::Enable | StepKind::Disable);
        keep(context, &Kept { record, changes })?;
        if !switched {
            self.note_server(context, name)?;
        }
        Ok(id)
    }

    /// The changes that can be undone, the newest first.
    pub fn server_history(&self, context: &ScopeContext) -> Result<Vec<ServerRecord>, EngineError> {
        let ids = ids(context)?.into_iter();
        ids.map(|id| Ok(kept(context, id)?.record)).collect()
    }

    /// Puts back what a change replaced, the last one unless told otherwise.
    /// Fails if a server was changed again in the meantime.
    pub fn undo_server(
        &self,
        context: &ScopeContext,
        id: Option<u64>,
    ) -> Result<ServerRecord, EngineError> {
        let _guard = context.acquire()?;
        let ids = ids(context)?;
        let id = match id {
            Some(id) if ids.contains(&id) => id,
            Some(id) => return Err(EngineError::NoSuchChange(id)),
            None => *ids.first().ok_or(EngineError::NoHistory)?,
        };
        let Kept { record, changes } = kept(context, id)?;
        let name = record.name.as_str();
        let policies = context.policies()?;
        let mut refused = Vec::new();
        let mut now = Vec::new();
        for change in &changes {
            let file = change.place.read()?;
            if let (Some(file), Some(before)) = (&file, &change.before) {
                let back = file.put_back(name, before);
                let back = back.map_err(|source| change.place.error(source))?;
                let entry = back.entries().into_iter().find(|entry| entry.name == name);
                if let Some(entry) = entry.filter(|entry| entry.enabled)
                    && let Ok(link) = &entry.link
                {
                    refused.extend(policies.check_server(name, link, &check(&entry)));
                }
            }
            let raw = file.and_then(|file| file.raw(name));
            if raw.as_ref().map(digest) != change.after {
                return Err(EngineError::ChangedSince {
                    id: record.id,
                    name: name.into(),
                });
            }
            now.push(raw);
        }
        refused.retain(|violation| violation.enforced);
        refused.dedup();
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused));
        }
        let steps = changes.iter().zip(&now).map(|(change, now)| {
            let edit = move |file: &File| match &change.before {
                Some(raw) => file.put_back(name, raw),
                None => file.remove(name),
            };
            (&change.place, now.as_ref(), edit)
        });
        change_all(context, name, steps)?;
        let path = record_path(context, record.id);
        fs::remove_file(&path).at("delete", &path)?;
        if !matches!(record.kind, StepKind::Enable | StepKind::Disable) {
            self.note_server(context, name)?;
        }
        Ok(record)
    }
}

/// What has to be done in one file, if anything, or why it cannot be done.
fn step(
    action: &ServerAction,
    file: &File,
    name: &str,
    is_there: bool,
) -> Result<Option<StepKind>, String> {
    let entries = file.entries();
    let entry = entries.iter().find(|entry| entry.name == name);
    match action {
        ServerAction::Put { link, replace } => {
            if entry.is_some_and(|entry| entry.link.as_ref() == Ok(link) && entry.enabled) {
                return Ok(None);
            }
            // Tried here, so that the plan already knows.
            file.put(name, link).map_err(|error| error.to_string())?;
            match (is_there, replace) {
                (false, _) => Ok(Some(StepKind::Add)),
                (true, true) => Ok(Some(StepKind::Replace)),
                (true, false) => Err(format!("it already has another server called `{name}`")),
            }
        }
        ServerAction::Remove => Ok(is_there.then_some(StepKind::Remove)),
        ServerAction::Enable | ServerAction::Disable => {
            let on = matches!(action, ServerAction::Enable);
            let Some(entry) = entry else { return Ok(None) };
            if entry.enabled == on {
                return Ok(None);
            }
            file.switch(name, on).map_err(|error| error.to_string())?;
            Ok(Some(if on {
                StepKind::Enable
            } else {
                StepKind::Disable
            }))
        }
    }
}

impl ServerPlan {
    fn add(&mut self, agent: &'static str, place: Place, kind: StepKind, before: Option<Raw>) {
        let mut same = self
            .steps
            .iter_mut()
            .filter(|step| step.path == place.path && step.place.private == place.private);
        if let Some(step) = same.next() {
            step.agents.push(agent);
            return;
        }
        self.steps.push(ServerStep {
            agents: vec![agent],
            path: place.path.clone(),
            kind,
            place,
            before,
        });
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Leaves out what only the user has in this project.
    pub(crate) fn keep_private(&mut self) {
        self.steps.retain(|step| step.place.private.is_none());
    }

    pub fn is_critical(&self) -> bool {
        let mut levels = self.findings.iter().map(|finding| finding.severity);
        levels.any(|level| level == Severity::Critical)
    }

    /// What a policy forbids. Nothing overrides this.
    pub fn refused(&self) -> Vec<Violation> {
        let all = self.violations.iter().cloned();
        all.filter(|violation| violation.enforced).collect()
    }

    pub(crate) fn permit(&self, allow_critical: bool) -> Result<(), EngineError> {
        if !allow_critical && self.is_critical() {
            return Err(EngineError::Blocked(vec![self.name.clone()]));
        }
        let refused = self.refused();
        if !refused.is_empty() {
            return Err(EngineError::NotAllowed(refused));
        }
        Ok(())
    }
}

/// All of them or none.
fn change_all<'a, E>(
    context: &ScopeContext,
    name: &str,
    steps: impl Iterator<Item = (&'a Place, Option<&'a Raw>, E)>,
) -> Result<Vec<Change>, EngineError>
where
    E: FnOnce(&File) -> Result<File, ServerError>,
{
    let is_own = |place: &Place| context.scope == Scope::User || place.private.is_some();
    let mut done: Vec<(Change, Option<Raw>)> = Vec::new();
    for (place, before, edit) in steps {
        match place.change(name, before, edit, is_own(place)) {
            Ok(after) => done.push((
                Change {
                    place: place.clone(),
                    before: before.cloned(),
                    after: after.as_ref().map(digest),
                },
                after,
            )),
            Err(error) => {
                for (change, after) in done.iter().rev() {
                    let back = |file: &File| match &change.before {
                        Some(raw) => file.put_back(name, raw),
                        None => file.remove(name),
                    };
                    let place = &change.place;
                    if let Err(second) = place.change(name, after.as_ref(), back, is_own(place)) {
                        return Err(EngineError::RollbackFailed(
                            Box::new(error),
                            Box::new(second),
                        ));
                    }
                }
                return Err(error);
            }
        }
    }
    Ok(done.into_iter().map(|(change, _)| change).collect())
}

fn records_dir(context: &ScopeContext) -> PathBuf {
    context.state.join("servers")
}

fn record_path(context: &ScopeContext, id: u64) -> PathBuf {
    records_dir(context).join(format!("{id}.json"))
}

fn ids(context: &ScopeContext) -> Result<Vec<u64>, EngineError> {
    let dir = records_dir(context);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error).at("read", &dir),
    };
    let id = |entry: fs::DirEntry| {
        let name = entry.file_name();
        name.to_str()?.strip_suffix(".json")?.parse().ok()
    };
    let mut ids: Vec<u64> = entries.flatten().filter_map(id).collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    Ok(ids)
}

fn next_id(context: &ScopeContext) -> Result<u64, EngineError> {
    Ok(ids(context)?.first().map_or(1, |last| last + 1))
}

fn kept(context: &ScopeContext, id: u64) -> Result<Kept, EngineError> {
    let path = record_path(context, id);
    let text = fs::read(&path).at("read", &path)?;
    serde_json::from_slice(&text)
        .map_err(std::io::Error::from)
        .at("understand", &path)
}

fn keep(context: &ScopeContext, kept: &Kept) -> Result<(), EngineError> {
    let dir = records_dir(context);
    fs::create_dir_all(&dir).at("create", &dir)?;
    let text = serde_json::to_vec(kept).expect("a record has only text as keys");
    write_as(&record_path(context, kept.record.id), &text, private())?;
    for old in ids(context)?.into_iter().skip(KEEP) {
        let path = record_path(context, old);
        fs::remove_file(&path).at("delete", &path)?;
    }
    Ok(())
}
