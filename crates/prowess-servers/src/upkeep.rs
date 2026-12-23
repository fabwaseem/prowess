// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Whether anybody still looks after the package of a server, as npm, PyPI and
//! GitHub say, and whether it was reported as malicious, as OSV says. Age alone says nothing: a small program can be finished.

use crate::Link;
use prowess_source::{Http, PostError};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use std::fmt;
use std::io::Read;
use std::sync::LazyLock;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(20);
/// PyPI sends every file of every version.
const LARGEST: u64 = 32 * 1024 * 1024;
const LONGEST_NOTE: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Index {
    Npm,
    Pypi,
}

/// What `npx` or `uvx` would get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Release {
    pub index: Index,
    pub name: String,
    /// Only if it is exactly one version.
    pub version: Option<String>,
}

impl fmt::Display for Release {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let index = match self.index {
            Index::Npm => "npm",
            Index::Pypi => "pypi",
        };
        write!(f, "{index}:{}", self.name)?;
        match &self.version {
            Some(version) => write!(f, "@{version}"),
            None => Ok(()),
        }
    }
}

impl Link {
    /// `None` for everything that is not plainly a package of npm or PyPI.
    pub fn release(&self) -> Option<Release> {
        let link = self.itself();
        let Self::Local { args, .. } = &*link else {
            return None;
        };
        let identity = self.identity();
        let (index, name) = match identity.split_once(':')? {
            ("npm", name) => (Index::Npm, name),
            ("pypi", name) => (Index::Pypi, name),
            _ => return None,
        };
        let plain = |c: char| c.is_ascii_alphanumeric() || "@/._-".contains(c);
        if !name.chars().all(plain) || name.contains("..") {
            return None;
        }
        let version = args.iter().find_map(|word| {
            let word = word.to_lowercase();
            let rest = word.strip_prefix(name)?;
            let version = rest.strip_prefix("==").or_else(|| rest.strip_prefix('@'))?;
            let exact = version.starts_with(|c: char| c.is_ascii_digit())
                && version.split(['-', '+']).next()?.matches('.').count() >= 1
                && version
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c))
                && !version.contains(".x");
            exact.then(|| version.to_string())
        });
        Some(Release {
            index,
            name: name.into(),
            version,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Nobody says otherwise.
    Kept,
    /// Its publisher tells people not to use it any more.
    Deprecated,
    /// Only the version that is used here.
    OldVersion,
    /// Closed by its publisher on PyPI.
    Archived,
    /// The repository with its source is closed.
    SourceArchived,
    /// PyPI stopped it, as it may do harm.
    Quarantined,
    /// It is in the public list of malicious packages.
    Malicious,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upkeep {
    pub state: State,
    /// What the publisher says about it.
    pub note: Option<String>,
    /// `owner/name` on GitHub.
    pub repository: Option<String>,
    /// Whether GitHub was asked and has answered.
    pub source_checked: bool,
}

impl Upkeep {
    /// `None` if there is nothing to worry about.
    pub fn problem(&self) -> Option<&'static str> {
        Some(match self.state {
            State::Kept => return None,
            State::Deprecated => "Its publisher no longer supports it",
            State::OldVersion => "Its publisher no longer supports this version",
            State::Archived => "Its project is archived, so it gets no more fixes",
            State::SourceArchived => "Its source code is archived, so it gets no more fixes",
            State::Quarantined => "PyPI has blocked it, because it may be harmful",
            State::Malicious => "It was reported as malicious",
        })
    }

    /// Whether it may do harm, and not only gets no more fixes.
    pub fn is_dangerous(&self) -> bool {
        matches!(self.state, State::Quarantined | State::Malicious)
    }

    pub fn advice(&self) -> &'static str {
        match self.state {
            State::Kept => "",
            State::OldVersion => "Use a newer version",
            State::Quarantined => "Remove it until you know why",
            State::Malicious => {
                "Remove it now. If it has already run, change the keys it could read"
            }
            _ => "Look for another server that does the same",
        }
    }
}

/// Where to ask.
#[derive(Debug, Clone)]
pub struct Indexes {
    npm: String,
    pypi: String,
    github: String,
    osv: String,
    http: Http,
}

impl Default for Indexes {
    fn default() -> Self {
        Self {
            npm: "https://registry.npmjs.org".into(),
            pypi: "https://pypi.org".into(),
            github: "https://api.github.com".into(),
            osv: "https://api.osv.dev".into(),
            http: Http::new(false, WAIT),
        }
    }
}

/// What an index says about a package.
struct Said {
    state: State,
    note: Option<String>,
    repository: Option<String>,
    newest: Option<String>,
}

static STATUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<meta name="pypi:project-status" content="(\w+)""#).expect("a valid pattern")
});
static GITHUB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^github:|^|github\.com[/:])([\w-]+)/([\w.-]+?)(?:\.git)?(?:[/#?].*)?$")
        .expect("a valid pattern")
});

impl Indexes {
    /// All of them below one address.
    pub fn at(address: &str) -> Self {
        let address = address.trim_end_matches('/');
        Self {
            npm: format!("{address}/npm"),
            pypi: format!("{address}/pypi"),
            github: format!("{address}/github"),
            osv: format!("{address}/osv"),
            http: Http::new(address.starts_with("http://127.0.0.1:"), WAIT),
        }
    }

    /// Asks the index about the package, OSV whether it was reported, and
    /// GitHub about its source.
    pub fn upkeep(&self, release: &Release) -> Result<Upkeep, String> {
        let said = match release.index {
            Index::Npm => self.npm(release),
            Index::Pypi => self.pypi(release),
        };
        // Without a version it is the newest that would run. Of a package that
        // is gone any report counts, as that is why it is gone.
        let newest = said.as_ref().ok().and_then(|said| said.newest.clone());
        let version = release.version.clone().or(newest);
        if let Some(note) = self.reported(release, version.as_deref())? {
            return Ok(Upkeep {
                state: State::Malicious,
                note: Some(note),
                repository: None,
                source_checked: false,
            });
        }
        let said = said?;
        let mut upkeep = Upkeep {
            state: said.state,
            note: said.note,
            repository: said.repository,
            source_checked: false,
        };
        if upkeep.state == State::Kept
            && let Some(repository) = &upkeep.repository
            && let Ok(found) = self.json(&format!("{}/repos/{repository}", self.github))
            && let Some(archived) = found["archived"].as_bool()
        {
            upkeep.source_checked = true;
            if archived {
                upkeep.state = State::SourceArchived;
            }
        }
        Ok(upkeep)
    }

    /// What the report says, if there is one about this version.
    fn reported(&self, release: &Release, version: Option<&str>) -> Result<Option<String>, String> {
        let ecosystem = match release.index {
            Index::Npm => "npm",
            Index::Pypi => "PyPI",
        };
        let mut question = json!({
            "package": { "name": release.name, "ecosystem": ecosystem },
        });
        if let Some(version) = version {
            question["version"] = version.into();
        }
        let failed = |why: String| format!("could not ask OSV: {why}");
        let address = format!("{}/v1/query", self.osv);
        let headers = [("content-type".into(), "application/json".into())];
        let body = question.to_string();
        let reply = self.http.post(&address, &headers, body.as_bytes(), WAIT);
        let reply = reply.map_err(|error| match error {
            PostError::Slow => failed("it took too long".into()),
            PostError::Failed(why) => failed(why),
        })?;
        if reply.status != 200 {
            return Err(failed(format!("it answered with {}", reply.status)));
        }
        let mut text = Vec::new();
        let read = reply.body.take(LARGEST).read_to_end(&mut text);
        read.map_err(|error| failed(error.to_string()))?;
        let found: Json =
            serde_json::from_slice(&text).map_err(|error| failed(error.to_string()))?;
        let about_it = |report: &&Json| {
            let affected = report["affected"].as_array().into_iter().flatten();
            let mut names = affected.filter_map(|one| one["package"]["name"].as_str());
            // The list also has weaknesses, which are another matter.
            report["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("MAL-"))
                && report["withdrawn"].is_null()
                && names.any(|name| name.eq_ignore_ascii_case(&release.name))
        };
        let mut reports = found["vulns"].as_array().into_iter().flatten();
        Ok(reports.find(about_it).map(|report| {
            let id = report["id"].as_str().unwrap_or_default();
            let summary = report["summary"].as_str().and_then(short);
            let summary = summary.unwrap_or_default();
            format!("{summary} https://osv.dev/{id}").trim().to_string()
        }))
    }

    fn json(&self, address: &str) -> Result<Json, String> {
        let text = self.http.get(address, LARGEST)?;
        serde_json::from_slice(&text).map_err(|error| format!("{address}: {error}"))
    }

    fn npm(&self, release: &Release) -> Result<Said, String> {
        let name = release.name.replace('/', "%2f");
        let of = |version: &str| self.json(&format!("{}/{name}/{version}", self.npm));
        // Some publishers write `false` or nothing to take it back.
        let newest = of("latest")?;
        let said = |state, note, repository| Said {
            state,
            note,
            repository,
            newest: newest["version"].as_str().map(String::from),
        };
        let note = |found: &Json| found["deprecated"].as_str().and_then(short);
        let repository = &newest["repository"];
        let repository = repository.as_str().or_else(|| repository["url"].as_str());
        let repository = repository.and_then(on_github);
        if let Some(note) = note(&newest) {
            return Ok(said(State::Deprecated, Some(note), repository));
        }
        if let Some(version) = &release.version
            && newest["version"].as_str() != Some(version)
            && let Some(note) = note(&of(version)?)
        {
            return Ok(said(State::OldVersion, Some(note), repository));
        }
        Ok(said(State::Kept, None, repository))
    }

    fn pypi(&self, release: &Release) -> Result<Said, String> {
        let page = format!("{}/simple/{}", self.pypi, release.name);
        let page = self.http.get(&page, LARGEST)?;
        // It is in the head, before anything that a publisher writes.
        let head = String::from_utf8_lossy(&page[..page.len().min(1000)]).into_owned();
        let status = STATUS.captures(&head).map(|found| found[1].to_string());
        let state = match status.as_deref() {
            Some("archived") => State::Archived,
            Some("deprecated") => State::Deprecated,
            Some("quarantined") => State::Quarantined,
            _ => State::Kept,
        };
        if state != State::Kept {
            return Ok(Said {
                state,
                note: None,
                repository: None,
                newest: None,
            });
        }
        let about = self.json(&format!("{}/pypi/{}/json", self.pypi, release.name))?;
        let said = |state, note, repository| Said {
            state,
            note,
            repository,
            newest: about["info"]["version"].as_str().map(String::from),
        };
        if let Some(version) = &release.version
            && let Some(files) = about["releases"][version].as_array()
            && !files.is_empty()
            && files.iter().all(|file| file["yanked"] == true)
        {
            let why = files[0]["yanked_reason"].as_str().and_then(short);
            return Ok(said(State::OldVersion, why, None));
        }
        Ok(said(State::Kept, None, source_of(&about["info"])))
    }
}

/// The links have any name that the publisher likes.
fn source_of(info: &Json) -> Option<String> {
    let links = info["project_urls"].as_object();
    let named = |wanted: &str| {
        let mut links = links.into_iter().flatten();
        let link = links.find(|(name, _)| name.to_lowercase().starts_with(wanted));
        link.and_then(|(_, link)| link.as_str())
    };
    ["repository", "source", "code", "github", "home"]
        .into_iter()
        .filter_map(named)
        .chain(info["home_page"].as_str())
        .filter(|link| link.contains("github.com"))
        .find_map(on_github)
}

fn on_github(address: &str) -> Option<String> {
    let found = GITHUB.captures(address.trim())?;
    let fits = !found[2].is_empty() && !matches!(&found[1], "sponsors" | "orgs" | "users");
    fits.then(|| format!("{}/{}", &found[1], &found[2]))
}

/// One line of other people's text.
fn short(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let line = words.join(" ");
    let short: String = line.chars().filter(|c| !c.is_control()).collect();
    let short: String = short.chars().take(LONGEST_NOTE).collect();
    (!short.is_empty()).then_some(short)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn release(line: &str) -> Option<String> {
        let mut words = line.split(' ').map(String::from);
        let link = Link::Local {
            command: words.next()?,
            args: words.collect(),
            env: BTreeMap::new(),
            cwd: None,
        };
        link.release().map(|release| release.to_string())
    }

    #[test]
    fn only_plain_packages_are_asked_about() {
        for (line, expected) in [
            ("npx -y @a/b", Some("npm:@a/b")),
            ("npx -y @a/b@latest", Some("npm:@a/b")),
            ("npx -y @a/b@1", Some("npm:@a/b")),
            ("npx -y @a/b@1.2.3", Some("npm:@a/b@1.2.3")),
            ("npx -y b@1.2.3-beta.1", Some("npm:b@1.2.3-beta.1")),
            ("cmd /c npx -y b@1.0.0", Some("npm:b@1.0.0")),
            ("uvx tool==2.1", Some("pypi:tool@2.1")),
            ("uvx --from tool==2.1.0 run", Some("pypi:tool@2.1.0")),
            ("npx --registry=https://x.example @a/b", None),
            ("npx -y ./own", None),
            ("node server.js", None),
            ("docker run -i a/b", None),
        ] {
            assert_eq!(release(line).as_deref(), expected, "{line}");
        }
    }

    #[test]
    fn a_repository_is_found_in_what_publishers_write() {
        for (text, expected) in [
            ("git+https://github.com/o/r.git", Some("o/r")),
            ("https://github.com/o/r/tree/main/src/x", Some("o/r")),
            ("https://github.com/o/r.js#readme", Some("o/r.js")),
            ("git@github.com:o/r.git", Some("o/r")),
            ("github:o/r", Some("o/r")),
            ("o/r", Some("o/r")),
            ("https://gitlab.com/o/r", None),
            ("https://github.com/sponsors/o", None),
            ("https://example.com/", None),
        ] {
            assert_eq!(on_github(text).as_deref(), expected, "{text}");
        }
    }
}
