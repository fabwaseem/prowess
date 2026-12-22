use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use crate::lockfile::Lockfile;
use prowess_agents::{Environment, Scope};
use prowess_source::Git;
use sha2::{Digest, Sha256};
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) const LOCKFILE: &str = "prowess.lock";
const LOCK_WAIT: Duration = Duration::from_secs(10);

/// Entry point. Holds no open files, so it is cheap to create.
#[derive(Debug, Clone)]
pub struct Engine {
    pub(crate) home: PathBuf,
    pub(crate) env: Environment,
    pub(crate) git: Git,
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
}

/// Held while state changes. The operating system releases it on exit.
pub(crate) struct ScopeGuard {
    _file: File,
}

impl Engine {
    /// `home` is Prowess's own folder, normally `~/.prowess`.
    pub fn new(home: PathBuf, env: Environment) -> Self {
        let git = Git::new(home.join("cache").join("git"));
        Self { home, env, git }
    }

    pub fn git(&self) -> &Git {
        &self.git
    }

    pub fn environment(&self) -> &Environment {
        &self.env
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
        }
    }

    pub fn project(&self, root: &Path) -> Result<ScopeContext, EngineError> {
        let base = fs::canonicalize(root).at("open", root)?;
        if fs::canonicalize(&self.env.home).is_ok_and(|home| home == base) {
            return Err(EngineError::ProjectIsHome);
        }
        let digest = format!("{:x}", Sha256::digest(base.to_string_lossy().as_bytes()));
        Ok(ScopeContext {
            scope: Scope::Project,
            lock_path: base.join(LOCKFILE),
            state: self
                .home
                .join("state")
                .join(format!("project-{}", &digest[..16])),
            base,
            env: self.env.clone(),
        })
    }
}

/// The closest folder with a lockfile, else the closest git repository, else
/// `cwd`. Never goes up to the home folder or beyond it.
pub fn find_project_root(cwd: &Path, home: &Path) -> PathBuf {
    let within: Vec<&Path> = cwd.ancestors().take_while(|dir| *dir != home).collect();
    let closest = |name: &str| within.iter().find(|dir| dir.join(name).exists());
    closest(LOCKFILE)
        .or_else(|| closest(".git"))
        .map_or_else(|| cwd.to_path_buf(), |dir| dir.to_path_buf())
}

impl ScopeContext {
    pub fn label(&self) -> &'static str {
        match self.scope {
            Scope::Project => "project",
            Scope::User => "user account",
        }
    }

    /// The real folder behind an entry such as `.claude/skills`.
    ///
    /// A cloned project is untrusted: its `.claude/skills` may be a link to
    /// anywhere. Project folders must therefore resolve inside the project.
    pub fn skills_dir(&self, dir: &str) -> Result<PathBuf, EngineError> {
        let wanted = self.env.resolve(self.scope, &self.base, dir);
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
