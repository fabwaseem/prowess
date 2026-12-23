// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A narrow wrapper around the user's `git`.
//!
//! It never checks anything out: commits go into a bare cache repository and
//! file contents are read from the object database.

use crate::SourceError;
use crate::Stop;
use crate::process::{Ran, RunError, run_until};
use crate::spec::Requested;
use prowess_core::sha256_hex;
use semver::Version;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// A backstop. Slow but moving downloads are fine; git itself gives up on
/// stalled ones after 30 seconds, see `http.lowSpeedTime` below.
const NETWORK_TIMEOUT: Duration = Duration::from_secs(900);
/// A file in a cache repository: the commit and depth of the history it has.
/// How many commits back it looks for what is new.
const RECENT: usize = 100;
const HISTORY_MARK: &str = "prowess-history";
/// The newest commit, until files are downloaded.
const HEAD_REF: &str = "refs/prowess/head";
const HEAD_LOCK: &str = "refs/prowess/head.lock";
const LOCAL_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct Git {
    cache: PathBuf,
    /// Set where a person can stop it.
    pub(crate) stop: Option<Stop>,
}

#[derive(Debug, Clone, Default)]
pub struct RemoteRefs {
    url: String,
    head: Option<String>,
    head_branch: Option<String>,
    branches: BTreeMap<String, String>,
    tags: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub revision: String,
    /// Set when the commit was found through a version tag.
    pub version: Option<Version>,
    /// The tag or branch that led here.
    pub reference: Option<String>,
    /// A branch moves by design. A tag should not.
    pub is_branch: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct TreeEntry {
    pub mode: String,
    pub oid: String,
    pub path: String,
}

impl TreeEntry {
    /// A file or a link, as opposed to a folder or a submodule.
    pub fn is_file(&self) -> bool {
        self.mode.starts_with('1') && self.mode != "160000"
    }
}

impl Git {
    pub fn new(cache: PathBuf) -> Self {
        Self { cache, stop: None }
    }

    /// From now on, `stop` ends what is being downloaded.
    pub fn stop_with(&mut self, stop: Stop) {
        self.stop = Some(stop);
    }

    pub fn version(&self) -> Result<String, SourceError> {
        let out = self.run(
            self.command(None).arg("--version"),
            "report its version",
            None,
            LOCAL_TIMEOUT,
        )?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    fn command(&self, repo: Option<&Path>) -> Command {
        let mut command = Command::new("git");
        // Set when running inside a git hook; they would redirect us.
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_OBJECT_DIRECTORY",
            "GIT_COMMON_DIR",
        ] {
            command.env_remove(name);
        }
        command
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("LC_ALL", "C");
        if std::env::var_os("GIT_SSH_COMMAND").is_none() {
            command.env(
                "GIT_SSH_COMMAND",
                "ssh -oBatchMode=yes -oConnectTimeout=30 -oServerAliveInterval=15",
            );
        }
        for setting in [
            "protocol.allow=never",
            "protocol.https.allow=always",
            "protocol.ssh.allow=always",
            "protocol.file.allow=always",
            "core.hooksPath=/dev/null",
            "gc.auto=0",
            "maintenance.auto=false",
            "fetch.recurseSubmodules=false",
            "http.lowSpeedLimit=1000",
            "http.lowSpeedTime=30",
        ] {
            command.args(["-c", setting]);
        }
        if let Some(repo) = repo {
            command.arg("--git-dir").arg(repo);
        }
        command
    }

    fn run(
        &self,
        command: &mut Command,
        action: &str,
        input: Option<Vec<u8>>,
        timeout: Duration,
    ) -> Result<Vec<u8>, SourceError> {
        let git_error = |detail: String| SourceError::Git {
            action: action.into(),
            detail,
        };
        let ran =
            run_until(command, input, timeout, self.stop.as_ref()).map_err(
                |error| match error {
                    RunError::NotFound => SourceError::GitMissing,
                    RunError::Timeout(limit) => {
                        SourceError::Timeout(limit.as_secs(), action.into())
                    }
                    RunError::Stopped => SourceError::Stopped,
                    RunError::Failed(detail) => git_error(detail),
                },
            )?;
        let Ran {
            status,
            stdout,
            stderr,
        } = ran;
        if status.success() {
            return Ok(stdout);
        }
        let stderr = String::from_utf8_lossy(&stderr);
        Err(git_error(if stderr.trim().is_empty() {
            format!("git gave no reason ({status})")
        } else {
            explain(&stderr)
        }))
    }

    /// What is needed to resolve every request in `wanted`.
    pub fn refs_for<'a>(
        &self,
        url: &str,
        mut wanted: impl Iterator<Item = &'a Requested>,
    ) -> Result<RemoteRefs, SourceError> {
        if wanted.all(|requested| *requested == Requested::Default) {
            self.fetch_head(url)
        } else {
            self.remote_refs(url)
        }
    }

    /// Fetches the newest commit of the default branch. Listing the branches
    /// first would take minutes for repositories with tens of thousands.
    fn fetch_head(&self, url: &str) -> Result<RemoteRefs, SourceError> {
        let repo = self.repo_dir(url);
        let _lock = self.lock(&repo)?;
        self.prepare(&repo, url)?;
        let mut args = vec!["--filter=blob:none"];
        // Asking for one commit would cut off a history that is here already.
        // Pointing at that history tells the server what not to send again.
        match fs::read_to_string(repo.join(HISTORY_MARK)) {
            Ok(mark) => {
                let known = mark.split(' ').next().unwrap_or_default();
                self.local(&repo, &["update-ref", HEAD_REF, known])?;
            }
            Err(_) => args.push("--depth=1"),
        }
        let refspec = format!("+HEAD:{HEAD_REF}");
        args.extend(["origin", &refspec]);
        self.download(&repo, &args, None, &format!("read {url}"))
            .map_err(|error| match error {
                SourceError::Git { detail, .. } if detail.contains("remote ref HEAD") => {
                    SourceError::Empty(url.into())
                }
                other => other,
            })?;
        let head = self.local(&repo, &["rev-parse", "--verify", HEAD_REF])?;
        Ok(RemoteRefs {
            url: url.into(),
            head: Some(head.trim().into()),
            ..RemoteRefs::default()
        })
    }

    fn local(&self, repo: &Path, args: &[&str]) -> Result<String, SourceError> {
        let mut command = self.command(Some(repo));
        command.args(args);
        let out = self.run(&mut command, "use the cache", None, LOCAL_TIMEOUT)?;
        Ok(String::from_utf8_lossy(&out).into_owned())
    }

    /// Sets a cache repository up, once. Others read it without taking the
    /// lock, and on Windows they fail while its settings are being replaced.
    fn prepare(&self, repo: &Path, url: &str) -> Result<(), SourceError> {
        // The last thing written below. The URL belongs to the folder's name.
        let settings = fs::read_to_string(repo.join("config"));
        if settings.is_ok_and(|text| text.contains("[remote \"origin\"]")) {
            return Ok(());
        }
        let mut init = self.command(None);
        init.args(["init", "--quiet", "--bare", "--template=", "--"])
            .arg(repo);
        self.run(&mut init, "create a cache repository", None, LOCAL_TIMEOUT)?;
        let mut remote = self.command(Some(repo));
        remote.args(["config", "remote.origin.url", url]);
        self.run(&mut remote, "set up the cache", None, LOCAL_TIMEOUT)
            .map(drop)
    }

    pub fn remote_refs(&self, url: &str) -> Result<RemoteRefs, SourceError> {
        let mut command = self.command(None);
        command.args([
            "ls-remote",
            "--symref",
            "--",
            url,
            "HEAD",
            "refs/heads/*",
            "refs/tags/*",
        ]);
        let out = self.run(&mut command, &format!("read {url}"), None, NETWORK_TIMEOUT)?;
        let mut refs = RemoteRefs {
            url: url.into(),
            ..RemoteRefs::default()
        };
        for line in String::from_utf8_lossy(&out).lines() {
            let Some((value, name)) = line.split_once('\t') else {
                continue;
            };
            if let Some(target) = value.strip_prefix("ref: ") {
                if name == "HEAD" {
                    refs.head_branch = target.strip_prefix("refs/heads/").map(String::from);
                }
            } else if name == "HEAD" {
                refs.head = Some(value.into());
            } else if let Some(branch) = name.strip_prefix("refs/heads/") {
                refs.branches.insert(branch.into(), value.into());
            } else if let Some(tag) = name.strip_prefix("refs/tags/") {
                // `x^{}` is the commit an annotated tag points to. It follows
                // `x`, so it overwrites the tag object's own ID.
                refs.tags
                    .insert(tag.strip_suffix("^{}").unwrap_or(tag).into(), value.into());
            }
        }
        Ok(refs)
    }

    fn repo_dir(&self, url: &str) -> PathBuf {
        self.cache.join(&sha256_hex(url.as_bytes())[..32])
    }

    /// Makes the file list of `revision` available locally and returns the
    /// cache repository. Content follows in [`Git::ensure_blobs`], because a
    /// skill is often a tiny part of its repository.
    pub(crate) fn fetch(&self, url: &str, revision: &str) -> Result<PathBuf, SourceError> {
        let repo = self.repo_dir(url);
        let present = || {
            let mut command = self.command(Some(&repo));
            command.args(["cat-file", "-e", &format!("{revision}^{{tree}}")]);
            repo.join("HEAD").is_file()
                && self
                    .run(&mut command, "look in the cache", None, LOCAL_TIMEOUT)
                    .is_ok()
        };
        if present() {
            return Ok(repo);
        }
        let _lock = self.lock(&repo)?;
        if present() {
            return Ok(repo); // Another process fetched it while we waited.
        }
        self.prepare(&repo, url)?;
        self.download(
            &repo,
            &["--filter=blob:none", "--depth=1", "origin", revision],
            None,
            &format!("download {revision} from {url}"),
        )?;
        Ok(repo)
    }

    /// One change to a cache repository at a time; git fails on its own locks.
    fn lock(&self, repo: &Path) -> Result<fs::File, SourceError> {
        let path = repo.with_extension("lock");
        let open = || {
            fs::create_dir_all(&self.cache)?;
            let file = fs::File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path)?;
            file.lock()?;
            Ok(file)
        };
        open().map_err(|source| SourceError::Io {
            path: path.clone(),
            source,
        })
    }

    fn download(
        &self,
        repo: &Path,
        args: &[&str],
        input: Option<Vec<u8>>,
        action: &str,
    ) -> Result<(), SourceError> {
        let mut command = self.command(Some(repo));
        command
            .args(["fetch", "--quiet", "--no-tags", "--no-write-fetch-head"])
            .args(args);
        let done = self.run(&mut command, action, input, NETWORK_TIMEOUT);
        if let Err(SourceError::Stopped | SourceError::Timeout(..)) = done {
            // It had no chance to tidy up, and these would be in the way of
            // the next one. Nobody else is in here: the caller has the lock.
            for left in ["shallow.lock", "packed-refs.lock", "config.lock", HEAD_LOCK] {
                drop(fs::remove_file(repo.join(left)));
            }
        }
        done.map(drop)
    }

    /// Downloads those of `oids` that are not here yet, all in one request,
    /// and returns the size of each.
    pub(crate) fn ensure_blobs(
        &self,
        repo: &Path,
        revision: &str,
        oids: &[&str],
    ) -> Result<HashMap<String, u64>, SourceError> {
        let total = oids.iter().collect::<HashSet<_>>().len();
        let mut sizes = self.blob_sizes(repo, oids)?;
        if sizes.len() == total {
            return Ok(sizes);
        }
        let _lock = self.lock(repo)?;
        // Someone else may have downloaded them while we waited.
        sizes = self.blob_sizes(repo, oids)?;
        if sizes.len() == total {
            return Ok(sizes);
        }
        let missing: BTreeSet<&str> = oids
            .iter()
            .copied()
            .filter(|oid| !sizes.contains_key(*oid))
            .collect();
        let list: String = missing.iter().flat_map(|oid| [*oid, "\n"]).collect();
        // While any ref exists, git refuses to fetch files it does not have.
        // Done here, so that a crash elsewhere cannot leave one in the way.
        self.local(repo, &["update-ref", "-d", HEAD_REF])?;
        let action = "download files";
        let some = ["--filter=blob:none", "--stdin", "origin"];
        match self.download(repo, &some, Some(list.into_bytes()), action) {
            // Some servers list files without content but refuse requests for
            // single files. Take the whole commit from those, but not after a
            // network failure, which more downloading would only make worse.
            Err(SourceError::Git { detail, .. }) if refuses_objects(&detail) => {
                let all = ["--refetch", "--no-filter", "--depth=1", "origin", revision];
                self.download(repo, &all, None, action)?;
            }
            result => result?,
        }
        sizes = self.blob_sizes(repo, oids)?;
        match oids.iter().find(|oid| !sizes.contains_key(**oid)) {
            Some(_) => Err(SourceError::GitOutput(action.into())),
            None => Ok(sizes),
        }
    }

    /// Finds the newest commits, among the last `depth` up to `head`, in which
    /// a folder had exactly the wanted content. `wanted` holds paths and git
    /// tree IDs. The files of the versions found are downloaded too.
    pub fn find_versions(
        &self,
        url: &str,
        head: &str,
        depth: usize,
        wanted: &[(&str, &str)],
    ) -> Result<Vec<Option<String>>, SourceError> {
        let repo = self.fetch(url, head)?;
        self.deepen(&repo, head, depth)?;
        let found = self.search(&repo, head, depth, wanted)?;

        let mut files = Vec::new();
        for ((_, tree), _) in wanted
            .iter()
            .zip(&found)
            .filter(|(_, commit)| commit.is_some())
        {
            files.extend(self.list_tree(&repo, tree)?);
        }
        let oids: Vec<&str> = files
            .iter()
            .filter(|entry| entry.is_file())
            .map(|entry| entry.oid.as_str())
            .collect();
        self.ensure_blobs(&repo, head, &oids)?;
        Ok(found)
    }

    /// Downloads the last `depth` commits before `head`, without file content.
    fn deepen(&self, repo: &Path, head: &str, depth: usize) -> Result<(), SourceError> {
        let mark = repo.join(HISTORY_MARK);
        let done = format!("{head} {depth}");
        let _lock = self.lock(repo)?;
        if fs::read_to_string(&mark).is_ok_and(|text| text == done) {
            return Ok(());
        }
        let depth = format!("--depth={depth}");
        let args = ["--filter=blob:none", &depth, "origin", head];
        self.download(repo, &args, None, "download the history")?;
        fs::write(&mark, done).map_err(|source| SourceError::Io { path: mark, source })
    }

    /// The titles of the commits after `from` up to `to` that changed the
    /// folder `path`, the newest first. Empty if `from` is not in the recent
    /// history of `to`.
    pub fn titles(
        &self,
        url: &str,
        from: &str,
        to: &str,
        path: &str,
        most: usize,
    ) -> Result<Vec<String>, SourceError> {
        let repo = self.fetch(url, to)?;
        self.deepen(&repo, to, RECENT)?;
        let action = "read the history";
        let mut before = self.command(Some(&repo));
        before.args(["merge-base", "--is-ancestor", from, to]);
        if self.run(&mut before, action, None, LOCAL_TIMEOUT).is_err() {
            return Ok(Vec::new());
        }
        let mut log = self.command(Some(&repo));
        let (max, range) = (format!("--max-count={most}"), format!("{from}..{to}"));
        log.args(["log", "--no-merges", "--format=%s", &max, &range, "--"]);
        if !path.is_empty() {
            log.arg(format!(":(literal){path}"));
        }
        let titles = self.run(&mut log, action, None, LOCAL_TIMEOUT)?;
        let titles = String::from_utf8_lossy(&titles);
        Ok(titles
            .lines()
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map(String::from)
            .collect())
    }

    fn search(
        &self,
        repo: &Path,
        head: &str,
        depth: usize,
        wanted: &[(&str, &str)],
    ) -> Result<Vec<Option<String>>, SourceError> {
        let action = "read the history";
        let mut list = self.command(Some(repo));
        let max = format!("--max-count={depth}");
        list.args(["rev-list", &max, head, "--"]);
        let commits = self.run(&mut list, action, None, LOCAL_TIMEOUT)?;
        let commits = String::from_utf8_lossy(&commits);
        let commits: Vec<&str> = commits.lines().collect();

        let mut questions = String::new();
        for commit in &commits {
            for (path, _) in wanted {
                questions.extend([*commit, ":", path, "\n"]);
            }
        }
        let mut check = self.command(Some(repo));
        check.args(["cat-file", "--batch-check=%(objectname)"]);
        let input = Some(questions.into_bytes());
        let answers = self.run(&mut check, action, input, LOCAL_TIMEOUT)?;
        let answers = String::from_utf8_lossy(&answers);
        let answers: Vec<&str> = answers.lines().collect();
        if answers.len() != commits.len() * wanted.len() {
            return Err(SourceError::GitOutput(action.into()));
        }
        let mut found = vec![None; wanted.len()];
        for (row, commit) in answers.chunks(wanted.len().max(1)).zip(&commits) {
            for ((answer, (_, tree)), slot) in row.iter().zip(wanted).zip(&mut found) {
                if slot.is_none() && answer == tree {
                    *slot = Some((*commit).to_string());
                }
            }
        }
        Ok(found)
    }

    /// Copies files into the cache, so that identical ones are not downloaded.
    /// Git finds content by its hash, so other files are never mistaken for it.
    pub(crate) fn seed(&self, repo: &Path, files: &[PathBuf]) -> Result<(), SourceError> {
        let mut list = String::new();
        for file in files {
            // Git does not accept the long form of Windows paths. A name with
            // a line break cannot be passed at all, and is downloaded instead.
            if let Some(path) = file.to_str().filter(|path| !path.contains(['\n', '\r'])) {
                list.extend([path.strip_prefix(r"\\?\").unwrap_or(path), "\n"]);
            }
        }
        if list.is_empty() {
            return Ok(());
        }
        let action = "copy files into the cache";
        let mut exact = self.command(Some(repo));
        exact.args(["hash-object", "-w", "--no-filters", "--stdin-paths"]);
        self.run(&mut exact, action, Some(list.clone().into()), LOCAL_TIMEOUT)?;
        // Installers on Windows may have changed the line ends. No attributes
        // are read, because those could name programs to run on each file.
        let mut unix = self.command(Some(repo));
        unix.env("GIT_ATTR_NOSYSTEM", "1")
            .args(["-c", "core.attributesFile=/dev/null"])
            .args(["-c", "core.autocrlf=input", "-c", "core.safecrlf=false"])
            .args(["hash-object", "-w", "--stdin-paths"]);
        self.run(&mut unix, action, Some(list.into()), LOCAL_TIMEOUT)
            .map(drop)
    }

    /// Sizes of the blobs that are present locally.
    fn blob_sizes(&self, repo: &Path, oids: &[&str]) -> Result<HashMap<String, u64>, SourceError> {
        if oids.is_empty() {
            return Ok(HashMap::new());
        }
        // Asking for the objects by name would be shorter, but git before 2.45
        // fails on the first one that is missing.
        let mut command = self.command(Some(repo));
        command.args([
            "cat-file",
            "--batch-all-objects",
            "--batch-check",
            "--unordered",
        ]);
        let out = self.run(&mut command, "look in the cache", None, LOCAL_TIMEOUT)?;
        let wanted: HashSet<&str> = oids.iter().copied().collect();
        Ok(String::from_utf8_lossy(&out)
            .lines()
            .filter_map(|line| {
                let (oid, rest) = line.split_once(' ')?;
                let size = rest.strip_prefix("blob ")?.parse().ok()?;
                wanted.contains(oid).then(|| (oid.to_string(), size))
            })
            .collect())
    }

    pub(crate) fn list_tree(
        &self,
        repo: &Path,
        revision: &str,
    ) -> Result<Vec<TreeEntry>, SourceError> {
        let action = "list the files in a commit";
        let mut command = self.command(Some(repo));
        command.args(["ls-tree", "-r", "-t", "-z", "--full-tree", revision]);
        let out = self.run(&mut command, action, None, LOCAL_TIMEOUT)?;
        out.split(|b| *b == 0)
            .filter(|record| !record.is_empty())
            .map(|record| {
                let parse = || {
                    let text = std::str::from_utf8(record).ok()?;
                    let (meta, path) = text.split_once('\t')?;
                    let mut meta = meta.split_ascii_whitespace();
                    let (mode, _, oid) = (meta.next()?, meta.next()?, meta.next()?);
                    Some(TreeEntry {
                        mode: mode.into(),
                        oid: oid.into(),
                        path: path.into(),
                    })
                };
                parse().ok_or_else(|| SourceError::GitOutput(action.into()))
            })
            .collect()
    }

    /// Reads blobs in the order given.
    pub(crate) fn read_blobs(
        &self,
        repo: &Path,
        oids: &[&str],
    ) -> Result<Vec<Vec<u8>>, SourceError> {
        if oids.is_empty() {
            return Ok(Vec::new());
        }
        let action = "read files from a commit";
        let mut command = self.command(Some(repo));
        command.args(["cat-file", "--batch"]);
        let input = oids
            .iter()
            .flat_map(|oid| [oid.as_bytes(), b"\n"])
            .flatten()
            .copied()
            .collect();
        let out = self.run(&mut command, action, Some(input), LOCAL_TIMEOUT)?;

        let broken = || SourceError::GitOutput(action.into());
        let mut rest = out.as_slice();
        let mut blobs = Vec::with_capacity(oids.len());
        for oid in oids {
            let end = rest.iter().position(|b| *b == b'\n').ok_or_else(broken)?;
            let header = std::str::from_utf8(&rest[..end]).map_err(|_| broken())?;
            let size: usize = header
                .strip_prefix(oid)
                .and_then(|h| h.strip_prefix(" blob "))
                .and_then(|size| size.parse().ok())
                .ok_or_else(broken)?;
            let start = end + 1;
            blobs.push(rest.get(start..start + size).ok_or_else(broken)?.to_vec());
            rest = rest.get(start + size + 1..).ok_or_else(broken)?;
        }
        Ok(blobs)
    }
}

fn refuses_objects(detail: &str) -> bool {
    ["unadvertised object", "not our ref"]
        .iter()
        .any(|text| detail.contains(text))
}

/// Turns git's most common failures into something a person can act on.
fn explain(stderr: &str) -> String {
    let lower = stderr.to_ascii_lowercase();
    let hint =
        if lower.contains("could not read username") || lower.contains("repository not found") {
            "the repository does not exist, or it is private and git has no access to it"
        } else if lower.contains("permission denied (publickey") {
            "the server refused your SSH key"
        } else if lower.contains("could not resolve host") {
            "the server could not be found; check your connection"
        } else {
            let line = stderr
                .lines()
                .map(str::trim)
                .find(|line| line.starts_with("fatal:") || line.starts_with("error:"))
                .or_else(|| stderr.lines().next())
                .unwrap_or("git gave no reason");
            return line
                .trim_start_matches("fatal: ")
                .trim_start_matches("error: ")
                .to_string();
        };
    hint.to_string()
}

pub(crate) fn tag_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

impl RemoteRefs {
    pub fn resolve(&self, requested: &Requested) -> Result<Resolved, SourceError> {
        let missing = |reference: &str| SourceError::NoSuchRef {
            url: self.url.clone(),
            reference: reference.into(),
        };
        match requested {
            Requested::Default => Ok(Resolved {
                revision: self
                    .head
                    .clone()
                    .ok_or_else(|| SourceError::Empty(self.url.clone()))?,
                version: None,
                reference: self.head_branch.clone(),
                is_branch: true,
            }),
            Requested::Commit(revision) => Ok(Resolved {
                revision: revision.clone(),
                version: None,
                reference: None,
                is_branch: false,
            }),
            // A tag wins over a branch with the same name, as in git itself.
            Requested::Ref(name) => match (self.tags.get(name), self.branches.get(name)) {
                (Some(revision), _) => Ok(Resolved {
                    revision: revision.clone(),
                    version: tag_version(name),
                    reference: Some(name.clone()),
                    is_branch: false,
                }),
                (None, Some(revision)) => Ok(Resolved {
                    revision: revision.clone(),
                    version: None,
                    reference: Some(name.clone()),
                    is_branch: true,
                }),
                (None, None) => Err(missing(name)),
            },
            Requested::Range(range) => self
                .tags
                .iter()
                .filter_map(|(tag, revision)| Some((tag_version(tag)?, tag, revision)))
                .filter(|(version, ..)| range.matches(version))
                .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(a.1)))
                .map(|(version, tag, revision)| Resolved {
                    revision: revision.clone(),
                    version: Some(version),
                    reference: Some(tag.clone()),
                    is_branch: false,
                })
                .ok_or_else(|| SourceError::NoMatchingVersion {
                    url: self.url.clone(),
                    range: range.to_string(),
                }),
        }
    }

    /// The highest stable version tag, for telling users a pin is behind.
    pub fn latest_version(&self) -> Option<Version> {
        self.tags
            .keys()
            .filter_map(|tag| tag_version(tag))
            .filter(|v| v.pre.is_empty())
            .max()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A console of its own is what `CREATE_NO_WINDOW` gives. Sharing ours
    /// means that the desktop app, which has none, would open a window.
    #[cfg(windows)]
    #[test]
    fn git_does_not_open_a_console_window() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("probe.ps1");
        let probe = r#"$api = Add-Type -Name K -PassThru -MemberDefinition '
            [DllImport("kernel32.dll")] public static extern uint GetConsoleProcessList(uint[] ids, uint size);
            [DllImport("kernel32.dll")] public static extern IntPtr GetConsoleWindow();'
            $ids = New-Object uint32[] 64
            $found = $api::GetConsoleProcessList($ids, 64)
            "window=$($api::GetConsoleWindow()) shared=$($ids[0..($found - 1)] -contains PARENT)""#;
        let probe = probe.replace("PARENT", &std::process::id().to_string());
        fs::write(&script, probe).unwrap();
        let alias = format!(
            "alias.probe=!powershell -NoProfile -ExecutionPolicy Bypass -File '{}'",
            script.display().to_string().replace('\\', "/")
        );
        let git = Git::new(dir.path().join("cache"));
        let mut command = git.command(None);
        command.args(["-c", &alias, "probe"]);
        // PowerShell alone takes 50 seconds for this on GitHub's ARM machines.
        let patience = Duration::from_secs(300);
        let out = git.run(&mut command, "probe", None, patience).unwrap();
        let out = String::from_utf8_lossy(&out);
        assert_eq!(out.trim(), "window=0 shared=False");
    }

    fn refs() -> RemoteRefs {
        let map = |items: &[&str]| {
            items
                .iter()
                .map(|n| (n.to_string(), format!("sha-{n}")))
                .collect()
        };
        RemoteRefs {
            url: "u".into(),
            head: Some("sha-main".into()),
            head_branch: Some("main".into()),
            branches: map(&["main", "v1.0.0"]),
            tags: map(&[
                "v1.0.0",
                "v1.2.0",
                "1.10.0",
                "v2.0.0-rc.1",
                "v2.0.0",
                "nightly",
            ]),
        }
    }

    #[test]
    fn resolves_requests() {
        for (text, revision, version, is_branch) in [
            ("^1.0", "sha-1.10.0", Some("1.10.0"), false),
            ("~1.2", "sha-v1.2.0", Some("1.2.0"), false),
            (">=1", "sha-v2.0.0", Some("2.0.0"), false),
            ("v1.0.0", "sha-v1.0.0", Some("1.0.0"), false),
            ("nightly", "sha-nightly", None, false),
            ("main", "sha-main", None, true),
        ] {
            let resolved = refs().resolve(&Requested::parse(text).unwrap()).unwrap();
            assert_eq!(resolved.revision, revision, "{text}");
            assert_eq!(
                resolved.version.map(|v| v.to_string()).as_deref(),
                version,
                "{text}"
            );
            assert_eq!(resolved.is_branch, is_branch, "{text}");
        }
        assert!(refs().resolve(&Requested::parse("^3").unwrap()).is_err());
        assert!(refs().resolve(&Requested::parse("gone").unwrap()).is_err());
        assert!(RemoteRefs::default().resolve(&Requested::Default).is_err());
        assert_eq!(refs().latest_version().unwrap().to_string(), "2.0.0");
    }
}
