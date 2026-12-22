//! Rules about which skills may be installed.
//!
//! There can be two policies: the organisation's, in a file outside the
//! project, and the project's own, under `[policy]` in `prowess.toml`. Each is
//! checked on its own and a skill has to pass both. A project can therefore
//! add rules, but has no way to take one away.

use crate::context::ScopeContext;
use crate::error::{EngineError, IoContext};
use crate::lockfile::LockEntry;
use crate::resolve::tag_version;
use prowess_audit::{Finding, Severity};
use prowess_core::is_valid_name;
use prowess_source::Requested;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::ErrorKind;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct Policy {
    /// Sources that may be used. Anything goes if this is absent.
    allow: Option<Vec<String>>,
    block: Vec<String>,
    /// Only a commit or a version tag, nothing that changes on its own.
    pin: bool,
    fail_on: Option<Level>,
    /// Agents that may get skills. All of them if this is absent.
    agents: Option<Vec<String>>,
    mode: Mode,
    exceptions: Vec<Exception>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    #[default]
    Enforce,
    Warn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Level {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Exception {
    skill: String,
    /// `source`, `pin`, `agent`, or the name of an audit rule.
    rule: String,
    reason: String,
    /// The last day it applies, as `2027-01-31`.
    expires: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Violation {
    /// `organisation` or `project`.
    pub policy: &'static str,
    pub skill: String,
    pub rule: String,
    pub reason: String,
    /// False if the policy only warns.
    pub enforced: bool,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            policy,
            skill,
            rule,
            reason,
            ..
        } = self;
        write!(f, "{skill}: {reason} [{policy} policy, {rule}]")
    }
}

/// The policies that apply in one place, by name.
#[derive(Debug, Clone, Default)]
pub struct Policies(Vec<(&'static str, Policy)>);

impl Policy {
    /// Reads a policy and refuses one that would not do what it says.
    fn check(self) -> Result<Self, String> {
        let patterns = self.allow.iter().flatten().chain(&self.block);
        for pattern in patterns {
            if pattern.trim() != pattern || pattern.is_empty() {
                return Err(format!("`{pattern}` is not a source pattern"));
            }
        }
        for id in self.agents.iter().flatten() {
            if prowess_agents::find(id).is_none() {
                return Err(format!("`{id}` is not a supported agent"));
            }
        }
        for exception in &self.exceptions {
            let Exception { skill, expires, .. } = exception;
            if !is_valid_name(skill) {
                return Err(format!("`{skill}` is not a valid skill name"));
            }
            if !is_date(expires) {
                return Err(format!("`{expires}` is not a date such as 2027-01-31"));
            }
            if exception.reason.trim().is_empty() {
                return Err(format!("the exception for `{skill}` needs a reason"));
            }
        }
        Ok(self)
    }

    /// Every broken rule, before exceptions: its name and what is wrong.
    fn broken(&self, entry: &LockEntry, findings: &[Finding]) -> Vec<(&'static str, String)> {
        let mut broken = Vec::new();
        let source = canonical(&entry.source);
        if let Some(pattern) = self.block.iter().find(|p| matches(p, &source)) {
            broken.push((
                "source",
                format!("{} is blocked by `{pattern}`", entry.source),
            ));
        }
        let allowed = |list: &Vec<String>| list.iter().any(|p| matches(p, &source));
        if !self.allow.as_ref().is_none_or(allowed) {
            broken.push((
                "source",
                format!("{} is not an allowed source", entry.source),
            ));
        }
        if self.pin && !is_pinned(entry) {
            let what = entry.deciding().unwrap_or("the newest version");
            let reason = format!("it follows {what}; ask for a version tag or a commit");
            broken.push(("pin", reason));
        }
        if let Some(agents) = &self.agents {
            let ids: Vec<_> = agents
                .iter()
                .filter_map(|id| prowess_agents::find(id))
                .collect();
            let known = |id: &String| ids.iter().any(|agent| agent.id == id);
            for id in entry.agents.iter().filter(|id| !known(id)) {
                broken.push(("agent", format!("{id} may not get skills")));
            }
        }
        let fails = |finding: &&Finding| {
            let level = self.fail_on.map(Level::severity);
            level.is_some_and(|level| finding.severity >= level)
        };
        for finding in findings.iter().filter(fails) {
            let line = finding.line.map(|line| format!(":{line}"));
            let place = format!("{}{}", finding.file, line.unwrap_or_default());
            let severity = finding.severity.label();
            broken.push((
                finding.rule,
                format!("{severity}: {} ({place})", finding.title),
            ));
        }
        broken
    }

    fn violations(
        &self,
        policy: &'static str,
        entry: &LockEntry,
        findings: &[Finding],
        today: &str,
    ) -> Vec<Violation> {
        let mut violations = Vec::new();
        for (rule, mut reason) in self.broken(entry, findings) {
            let mut exceptions = self
                .exceptions
                .iter()
                .filter(|exception| exception.skill == entry.name && exception.rule == rule);
            // Dates in this form sort as text.
            if exceptions.clone().any(|e| e.expires.as_str() >= today) {
                continue;
            }
            if let Some(old) = exceptions.next() {
                reason += &format!("; an exception ended on {}", old.expires);
            }
            violations.push(Violation {
                policy,
                skill: entry.name.clone(),
                rule: rule.into(),
                reason,
                enforced: self.mode == Mode::Enforce,
            });
        }
        violations
    }
}

impl Level {
    fn severity(self) -> Severity {
        match self {
            Self::Low => Severity::Low,
            Self::Medium => Severity::Medium,
            Self::High => Severity::High,
            Self::Critical => Severity::Critical,
        }
    }
}

impl Policies {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn check(&self, entry: &LockEntry, findings: &[Finding]) -> Vec<Violation> {
        let today = today();
        let each = self.0.iter();
        each.flat_map(|(name, policy)| policy.violations(name, entry, findings, &today))
            .collect()
    }
}

impl ScopeContext {
    pub fn policies(&self) -> Result<Policies, EngineError> {
        let mut policies = Vec::new();
        let (path, required) = &self.policy;
        match std::fs::read_to_string(path) {
            Ok(text) => policies.push(("organisation", read(&text, path)?)),
            // A policy that was asked for but is missing must not mean "none".
            Err(error) if error.kind() == ErrorKind::NotFound && !required => {}
            Err(error) => return Err(error).at("read", path),
        }
        if let Some(policy) = self.manifest()?.and_then(|manifest| manifest.policy) {
            policies.push(("project", policy));
        }
        Ok(Policies(policies))
    }
}

fn read(text: &str, path: &Path) -> Result<Policy, EngineError> {
    let policy = toml::from_str::<Policy>(text).map_err(|error| error.message().to_string());
    policy
        .and_then(Policy::check)
        .map_err(|reason| EngineError::Policy {
            path: path.to_path_buf(),
            reason,
        })
}

/// The `[policy]` table of a manifest.
pub(crate) fn from_manifest(text: &str) -> Result<Option<Policy>, String> {
    #[derive(Deserialize)]
    struct Part {
        policy: Option<Policy>,
    }
    let part: Part = toml::from_str(text).map_err(|error| error.message().to_string())?;
    part.policy.map(Policy::check).transpose()
}

fn is_pinned(entry: &LockEntry) -> bool {
    if entry.source.starts_with("path:") {
        return true;
    }
    match entry.deciding().map(Requested::parse) {
        Some(Ok(Requested::Commit(_))) => true,
        Some(Ok(Requested::Ref(tag))) => tag_version(&tag).is_some(),
        _ => false,
    }
}

/// One spelling for each source, so that writing a blocked repository's
/// address another way does not get around the rule.
fn canonical(source: &str) -> String {
    let lower = source.to_ascii_lowercase();
    let Some(url) = lower.strip_prefix("git:") else {
        return lower;
    };
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (host, path) = rest.split_at(rest.find(['/', ':']).unwrap_or(rest.len()));
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.strip_prefix("www.").unwrap_or(host);
    // `:22/owner` is a port in a URL, but `:22/repo` an owner in `git@host:`.
    let path = match path.strip_prefix(':').and_then(|rest| rest.split_once('/')) {
        Some((port, rest)) if url.contains("://") && port.parse::<u16>().is_ok() => rest,
        _ => path.trim_start_matches([':', '/']),
    };
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    match host {
        "github.com" | "ssh.github.com" => format!("github:{path}"),
        "gitlab.com" | "altssh.gitlab.com" => format!("gitlab:{path}"),
        _ => lower,
    }
}

/// `*` stands for any text. `owner/repo` means GitHub, as everywhere else.
fn matches(pattern: &str, source: &str) -> bool {
    let known = ["github:", "gitlab:", "git:", "web:", "path:"];
    let pattern = pattern.to_ascii_lowercase();
    let pattern = if pattern == "*" || known.iter().any(|kind| pattern.starts_with(kind)) {
        pattern
    } else {
        format!("github:{pattern}")
    };
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = source.strip_prefix(first) else {
        return false;
    };
    let mut parts = parts.peekable();
    if parts.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    true
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |text: &str, len: usize| {
        let digits = text.len() == len && text.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| text.parse::<u32>().ok()).flatten()
    };
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    number(year, 4).is_some()
        && number(month, 2).is_some_and(|month| (1..=12).contains(&month))
        && number(day, 2).is_some_and(|day| (1..=31).contains(&day))
}

fn today() -> String {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    date_of(elapsed.map_or(0, |elapsed| elapsed.as_secs() / 86_400))
}

/// The date `days` after 1970-01-01, in UTC.
fn date_of(mut days: u64) -> String {
    let leap = |year: u64| {
        year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100))
    };
    let mut year = 1970;
    while days >= 365 + u64::from(leap(year)) {
        days -= 365 + u64::from(leap(year));
        year += 1;
    }
    let february = 28 + u64::from(leap(year));
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", days + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(source: &str, requested: Option<&str>) -> LockEntry {
        LockEntry {
            name: "a".into(),
            source: source.into(),
            requested: requested.map(String::from),
            agents: vec!["codex".into()],
            ..LockEntry::default()
        }
    }

    fn rules(policy: &str, entry: &LockEntry) -> Vec<String> {
        let policy = read(policy, Path::new("p")).unwrap();
        let found = policy.violations("project", entry, &[], "2026-06-15");
        found.into_iter().map(|violation| violation.rule).collect()
    }

    #[test]
    fn sources_match_however_they_are_written() {
        let policy = "block = [\"Bad/*\"]";
        for source in [
            "github:bad/x",
            "github:BAD/x",
            "git:git@github.com:bad/x.git",
            "git:ssh://git@github.com/bad/x",
            "git:ssh://git@ssh.github.com:443/bad/x.git",
            "git:https://www.GitHub.com/bad/x/",
        ] {
            assert_eq!(rules(policy, &entry(source, None)), ["source"], "{source}");
        }
        for source in ["github:good/bad", "github:badly/x", "gitlab:bad/x"] {
            assert!(rules(policy, &entry(source, None)).is_empty(), "{source}");
        }
        let digits = "block = [\"1bad/*\", \"22/*\"]";
        for source in ["git:git@github.com:1bad/x", "git:git@github.com:22/x"] {
            assert_eq!(rules(digits, &entry(source, None)), ["source"], "{source}");
        }
        let allow = "allow = [\"us/*\", \"git:https://git.us.example/*\"]";
        assert!(rules(allow, &entry("github:us/x", None)).is_empty());
        assert!(rules(allow, &entry("git:https://git.us.example/x", None)).is_empty());
        for source in [
            "github:usual/x",
            "path:x",
            "git:https://evil.example/https://git.us.example/x",
            "git:https://git.us.example.evil.com/x",
        ] {
            assert_eq!(rules(allow, &entry(source, None)), ["source"], "{source}");
        }
        assert!(matches("a/*-skills", "github:a/our-skills"));
        assert!(!matches("a/*-skills", "github:a/our-skills-2"));
        assert!(matches("*/x*y", "github:a/xzy"));
    }

    #[test]
    fn pins_and_agents() {
        let commit = "a".repeat(40);
        let pin = "pin = true";
        for good in ["v1.2.0", &commit] {
            assert!(rules(pin, &entry("github:o/r", Some(good))).is_empty());
        }
        for bad in [None, Some("main"), Some("^1")] {
            assert_eq!(rules(pin, &entry("github:o/r", bad)), ["pin"]);
        }
        assert!(rules(pin, &entry("path:x", None)).is_empty());
        let agents = "agents = [\"claude\"]";
        assert_eq!(rules(agents, &entry("github:o/r", None)), ["agent"]);
    }

    #[test]
    fn exceptions_end() {
        let policy = |date: &str| {
            format!(
                "pin = true\n[[exceptions]]\nskill = \"a\"\nrule = \"pin\"\nreason = \"r\"\nexpires = \"{date}\""
            )
        };
        let entry = entry("github:o/r", None);
        assert!(rules(&policy("2026-06-15"), &entry).is_empty());
        assert_eq!(rules(&policy("2026-06-14"), &entry), ["pin"]);
        for bad in ["", "tomorrow", "2026-6-1", "2026-13-01"] {
            assert!(read(&policy(bad), Path::new("p")).is_err(), "{bad}");
        }
        assert!(read("blok = []", Path::new("p")).is_err());
        assert!(read("fail-on = \"severe\"", Path::new("p")).is_err());
    }

    #[test]
    fn dates() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(19_782), "2024-02-29");
        assert_eq!(date_of(20_088), "2024-12-31");
        assert_eq!(date_of(20_089), "2025-01-01");
    }
}
