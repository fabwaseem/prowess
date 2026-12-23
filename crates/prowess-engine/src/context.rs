// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use crate::known::Known;
use crate::lockfile::Lockfile;
use crate::manifest::MANIFEST;
use prowess_agents::{Environment, Scope, app_folders, program_folders};
use prowess_core::sha256_hex;
use prowess_servers::Registry;
use prowess_source::{Git, Stop};
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(crate) const LOCKFILE: &str = "prowess.lock";
const LOCK_WAIT: Duration = Duration::from_secs(10);

/// Entry point. Holds no open files, so it is cheap to create.
#[derive(Debug, Clone)]
pub struct Engine {
    pub(crate) home: PathBuf,
    pub(crate) env: Environment,
    pub(crate) git: Git,
    /// The organisation's policy, and whether it has to exist.
    policy: (PathBuf, bool),
    /// Another MCP registry than the official one.
    registry: Option<String>,
    /// Another list of popular skills than the project's own.
    pub(crate) catalogue: Option<String>,
    /// Another list of the registry's servers than the project's own.
    pub(crate) server_list: Option<String>,
    /// Another place than npm, PyPI and GitHub, for all three.
    pub(crate) packages: Option<String>,
    /// Another place for the public lists of plugins, one file per agent.
    pub(crate) plugin_lists: Option<String>,
    /// What is known about folders, if that is to be kept.
    pub(crate) known: Option<Arc<Known>>,
}

/// One place skills are installed into: a project, or the user's home.
#[derive(Debug, Clone)]
pub struct ScopeContext {
    pub scope: Scope,
    /// The project folder, or the home folder.
    pub base: PathBuf,
    pub lock_path: PathBuf,
    pub(crate) state: PathBuf,
    pub(crate) env: Environment,
    pub(crate) policy: (PathBuf, bool),
}

/// Held while state changes. The operating system releases it on exit.
pub(crate) struct ScopeGuard {
    _file: File,
}

impl Engine {
    /// `home` is Prowess's own folder, normally `~/.prowess`.
    pub fn new(home: PathBuf, env: Environment) -> Self {
        let git = Git::new(home.join("cache").join("git"));
        let policy = (home.join("policy.toml"), false);
        Self {
            home,
            env,
            git,
            policy,
            registry: None,
            catalogue: None,
            server_list: None,
            packages: None,
            plugin_lists: None,
            known: None,
        }
    }

    /// For a program in which a person can stop a download.
    pub fn stop_with(&mut self, stop: Stop) {
        self.git.stop_with(stop);
    }

    /// Set up as the user's environment says. Relative paths in it start at
    /// `cwd`. `None` if there is no home folder.
    pub fn from_environment(cwd: &Path) -> Option<Self> {
        let variable = |name| std::env::var_os(name).filter(|value| !value.is_empty());
        let home = std::env::home_dir().filter(|home| home.is_absolute())?;
        // A relative value would mean a different place for each folder.
        let state =
            variable("PROWESS_HOME").map_or_else(|| home.join(".prowess"), |path| cwd.join(path));
        let env = Environment {
            apps: app_folders(&home),
            claude_config_dir: variable("CLAUDE_CONFIG_DIR").map(PathBuf::from),
            moved: prowess_servers::variables()
                .chain(prowess_plugins::variables())
                .chain(prowess_agents::guide_variables())
                .filter_map(|name| Some((name, PathBuf::from(variable(name)?))))
                .collect(),
            path: {
                let path = variable("PATH");
                let path = path.iter().flat_map(std::env::split_paths);
                path.chain(program_folders(&home)).collect()
            },
            home,
        };
        let mut engine = Self::new(state, env);
        // If the settings are broken, whoever needs them says so.
        prowess_agents::set_own_agents(engine.own_agents().unwrap_or_default());
        engine.registry = std::env::var("PROWESS_MCP_REGISTRY")
            .ok()
            .filter(|address| !address.is_empty());
        engine.catalogue = std::env::var("PROWESS_CATALOGUE")
            .ok()
            .filter(|address| !address.is_empty());
        engine.server_list = std::env::var("PROWESS_SERVERS")
            .ok()
            .filter(|address| !address.is_empty());
        engine.packages = std::env::var("PROWESS_PACKAGES")
            .ok()
            .filter(|address| !address.is_empty());
        engine.plugin_lists = std::env::var("PROWESS_PLUGINS")
            .ok()
            .filter(|address| !address.is_empty());
        Some(match variable("PROWESS_POLICY") {
            Some(path) => engine.with_policy(cwd.join(path)),
            None => engine,
        })
    }

    /// Uses the organisation's policy at `path`, which then has to exist.
    pub fn with_policy(mut self, path: PathBuf) -> Self {
        self.policy = (path, true);
        self
    }

    /// Where MCP servers are looked up.
    pub fn registry(&self) -> Registry {
        self.registry
            .as_deref()
            .map_or_else(Registry::default, Registry::at)
    }

    pub fn git(&self) -> &Git {
        &self.git
    }

    pub fn environment(&self) -> &Environment {
        &self.env
    }

    /// Another address for the list of popular skills.
    pub fn use_catalogue(&mut self, address: String) {
        self.catalogue = Some(address);
    }

    pub fn catalog_path(&self) -> PathBuf {
        self.home.join("catalog.db")
    }

    pub fn cache_path(&self) -> PathBuf {
        self.home.join("cache")
    }

    pub fn user(&self) -> ScopeContext {
        ScopeContext {
            scope: Scope::User,
            base: self.env.home.clone(),
            lock_path: self.home.join(LOCKFILE),
            state: self.home.join("state").join("user"),
            env: self.env.clone(),
            policy: self.policy.clone(),
        }
    }

    pub fn project(&self, root: &Path) -> Result<ScopeContext, EngineError> {
        let base = fs::canonicalize(root).at("open", root)?;
        if fs::canonicalize(&self.env.home).is_ok_and(|home| home == base) {
            return Err(EngineError::ProjectIsHome);
        }
        let digest = sha256_hex(base.to_string_lossy().as_bytes());
        Ok(ScopeContext {
            scope: Scope::Project,
            lock_path: base.join(LOCKFILE),
            state: self
                .home
                .join("state")
                .join(format!("project-{}", &digest[..16])),
            base,
            env: self.env.clone(),
            policy: self.policy.clone(),
        })
    }
}

/// The closest folder with a manifest or lockfile, else the closest git repository, else
/// `cwd`. Never goes up to the home folder or beyond it.
pub fn find_project_root(cwd: &Path, home: &Path) -> PathBuf {
    let within: Vec<&Path> = cwd.ancestors().take_while(|dir| *dir != home).collect();
    let closest = |name: &str| within.iter().find(|dir| dir.join(name).exists());
    let managed = |dir: &&&Path| {
        [MANIFEST, LOCKFILE]
            .iter()
            .any(|name| dir.join(name).exists())
    };
    let project = within.iter().find(managed);
    project
        .or_else(|| closest(".git"))
        .map_or_else(|| cwd.to_path_buf(), |dir| dir.to_path_buf())
}

/// Folders that hold other people's projects, or nothing but build results.
const SKIPPED: &[&str] = &["node_modules", "target", "vendor", "dist", "build"];

/// Every folder at or below `root` with a manifest or lockfile, sorted. Links
/// and hidden folders are not followed.
pub fn find_projects(root: &Path, home: &Path) -> Result<Vec<PathBuf>, EngineError> {
    let mut found = Vec::new();
    let mut open = vec![root.to_path_buf()];
    while let Some(dir) = open.pop() {
        let managed = [MANIFEST, LOCKFILE]
            .iter()
            .any(|name| dir.join(name).exists());
        if managed && dir != home {
            found.push(dir.clone());
        }
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            // One private folder should not stop the search.
            Err(_) if dir != root => continue,
            Err(error) => return Err(error).at("read", &dir),
        };
        for entry in entries {
            let entry = entry.at("read", &dir)?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let skipped = name.starts_with('.') || SKIPPED.contains(&&*name);
            let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
            if is_dir && !skipped && !crate::fsx::is_link(&entry.path()) {
                open.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

impl ScopeContext {
    pub fn label(&self) -> &'static str {
        match self.scope {
            Scope::Project => "project",
            Scope::User => "user account",
        }
    }

    /// The real folder behind an entry such as `.claude/skills`, or the real
    /// file behind one such as `.mcp.json`.
    ///
    /// A cloned project is untrusted: its `.claude/skills` may be a link to
    /// anywhere. Project folders must therefore resolve inside the project.
    pub fn skills_dir(&self, dir: &str) -> Result<PathBuf, EngineError> {
        self.real(self.env.resolve(self.scope, &self.base, dir))
    }

    pub(crate) fn real(&self, wanted: PathBuf) -> Result<PathBuf, EngineError> {
        let mut existing = wanted.as_path();
        let mut missing = Vec::new();
        let real = loop {
            match fs::canonicalize(existing) {
                Ok(real) => break real,
                // A link to nothing would be followed when creating folders.
                Err(_) if crate::fsx::is_link(existing) => {
                    return Err(EngineError::EscapesProject(existing.to_path_buf()));
                }
                Err(error) => match (existing.parent(), existing.file_name()) {
                    (Some(parent), Some(name)) => {
                        missing.push(name.to_os_string());
                        existing = parent;
                    }
                    _ => return Err(error).at("open", &wanted),
                },
            }
        };
        if self.scope == Scope::Project && !real.starts_with(&self.base) {
            return Err(EngineError::EscapesProject(wanted));
        }
        Ok(missing
            .iter()
            .rev()
            .fold(real, |path, name| path.join(name)))
    }

    pub fn lockfile(&self) -> Result<Lockfile, EngineError> {
        Lockfile::read(&self.lock_path, self.scope)
    }

    pub(crate) fn acquire(&self) -> Result<ScopeGuard, EngineError> {
        fs::create_dir_all(&self.state).at("create", &self.state)?;
        let path = self.state.join("lock");
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .at("open", &path)?;
        let started = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if started.elapsed() < LOCK_WAIT => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(TryLockError::WouldBlock) => return Err(EngineError::Busy(self.label())),
                Err(TryLockError::Error(error)) => return Err(error).at("lock", &path),
            }
        }
        // For people looking at the state folder. Written under the lock,
        // because the temporary name is shared within a process.
        let note = self.state.join("base.txt");
        if !note.exists() {
            write_atomic(&note, self.base.to_string_lossy().as_bytes())?;
        }
        Ok(ScopeGuard { _file: file })
    }
}
