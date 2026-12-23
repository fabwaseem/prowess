// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Rules about which skills and MCP servers may be installed.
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
use prowess_servers::{Link, is_server_name};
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
    servers: Option<ServerRules>,
    exceptions: Vec<Exception>,
}

/// The same questions about MCP servers. Without them, any server will do.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
struct ServerRules {
    allow: Option<Vec<String>>,
    block: Vec<String>,
    /// Only packages with an exact version. Does not concern addresses.
    pin: bool,
    fail_on: Option<Level>,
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
    /// Either this or `server`.
    skill: Option<String>,
    server: Option<String>,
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
    #[serde(flatten)]
    pub subject: Subject,
    pub rule: String,
    pub reason: String,
    /// False if the policy only warns.
    pub enforced: bool,
}

/// Whom a rule is about: `"skill": "pdf"` or `"server": "linear"` in JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Subject {
    Skill(String),
    Server(String),
    Plugin(String),
}

impl Subject {
    pub fn name(&self) -> &str {
        match self {
            Self::Skill(name) | Self::Server(name) | Self::Plugin(name) => name,
        }
    }
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Skill(name) => f.write_str(name),
            Self::Plugin(name) => write!(f, "the plugin {name}"),
            Self::Server(name) => write!(f, "the server {name}"),
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            policy,
            subject,
            rule,
            reason,
            ..
        } = self;
        write!(f, "{subject}: {reason} [{policy} policy, {rule}]")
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
        let servers = self.servers.iter();
        for pattern in servers.flat_map(|s| s.allow.iter().flatten().chain(&s.block)) {
            let known = SERVER_KINDS.iter().any(|kind| pattern.starts_with(kind));
            if pattern.trim() != pattern || !(known || pattern == "*") {
                return Err(format!(
                    "`{pattern}` is not a server pattern; it starts with one of: {}",
                    SERVER_KINDS.join(", ")
                ));
            }
        }
        for id in self.agents.iter().flatten() {
            if prowess_agents::find(id).is_none() {
                return Err(format!("`{id}` is not a supported agent"));
            }
        }
        for exception in &self.exceptions {
            let expires = &exception.expires;
            let name = match (&exception.skill, &exception.server) {
                (Some(skill), None) if is_valid_name(skill) => skill,
                (None, Some(server)) if is_server_name(server) => server,
                (Some(name), None) | (None, Some(name)) => {
                    return Err(format!("`{name}` is not a valid name"));
                }
                _ => return Err("an exception is for one `skill` or one `server`".into()),
            };
            if !is_date(expires) {
                return Err(format!("`{expires}` is not a date such as 2027-01-31"));
            }
            if exception.reason.trim().is_empty() {
                return Err(format!("the exception for `{name}` needs a reason"));
            }
        }
        Ok(self)
    }

    fn broken_source(&self, name: &str) -> Vec<(&'static str, String)> {
        let source = canonical(name);
        let mut broken = Vec::new();
        if let Some(pattern) = self.block.iter().find(|p| matches(p, &source)) {
            broken.push(("source", format!("{name} is blocked by `{pattern}`")));
        }
        let allowed = |list: &Vec<String>| list.iter().any(|p| matches(p, &source));
        if !self.allow.as_ref().is_none_or(allowed) {
            broken.push(("source", format!("{name} is not an allowed source")));
        }
        broken
    }

    fn broken_agents<'a>(
        &self,
        agents: impl Iterator<Item = &'a str>,
        what: &str,
    ) -> Vec<(&'static str, String)> {
        let Some(allowed) = &self.agents else {
            return Vec::new();
        };
        let known = |id: &str| {
            let mut allowed = allowed.iter().filter_map(|id| prowess_agents::find(id));
            allowed.any(|agent| agent.id == id)
        };
        agents
            .filter(|id| !known(id))
            .map(|id| ("agent", format!("{id} may not get {what}")))
            .collect()
    }

    /// Every broken rule, before exceptions: its name and what is wrong.
    fn broken(&self, entry: &LockEntry, findings: &[Finding]) -> Vec<(&'static str, String)> {
        let mut broken = self.broken_source(&entry.source);
        let agents = entry.agents.iter().map(String::as_str);
        broken.extend(self.broken_agents(agents, "skills"));
        if self.pin && !is_pinned(entry) {
            let what = entry.deciding().unwrap_or("the newest version");
            let reason = format!("it follows {what}; ask for a version tag or a commit");
            broken.push(("pin", reason));
        }
        let fails = |finding: &&Finding| reaches(self.fail_on, finding.severity);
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
        subject: &Subject,
        broken: Vec<(&str, String)>,
        today: &str,
    ) -> Vec<Violation> {
        let mut violations = Vec::new();
        for (rule, mut reason) in broken {
            let concerns = |exception: &&Exception| {
                let name = match subject {
                    Subject::Skill(_) => &exception.skill,
                    Subject::Server(_) => &exception.server,
                    // There is no word for them in an exception.
                    Subject::Plugin(_) => &None,
                };
                name.as_deref() == Some(subject.name()) && exception.rule == rule
            };
            let mut exceptions = self.exceptions.iter().filter(concerns);
            // Dates in this form sort as text.
            if exceptions.clone().any(|e| e.expires.as_str() >= today) {
                continue;
            }
            if let Some(old) = exceptions.next() {
                reason += &format!("; an exception ended on {}", old.expires);
            }
            violations.push(Violation {
                policy,
                subject: subject.clone(),
                rule: rule.into(),
                reason,
                enforced: self.mode == Mode::Enforce,
            });
        }
        violations
    }
}

impl ServerRules {
    fn broken(
        &self,
        link: &Link,
        findings: &[prowess_servers::Finding],
    ) -> Vec<(&'static str, String)> {
        let mut broken = Vec::new();
        let what = link.identity();
        if let Some(pattern) = self.block.iter().find(|p| names_server(p, &what)) {
            broken.push(("source", format!("{what} is blocked by `{pattern}`")));
        }
        let allowed = |list: &Vec<String>| list.iter().any(|p| names_server(p, &what));
        if !self.allow.as_ref().is_none_or(allowed) {
            broken.push(("source", format!("{what} is not an allowed server")));
        }
        if self.pin && !link.is_pinned() {
            let reason = "its version is open; name an exact one";
            broken.push(("pin", reason.into()));
        }
        for finding in findings {
            if reaches(self.fail_on, finding.severity) {
                let severity = finding.severity.label();
                broken.push((finding.rule, format!("{severity}: {}", finding.title)));
            }
        }
        broken
    }
}

fn reaches(level: Option<Level>, severity: Severity) -> bool {
    level.is_some_and(|level| severity >= level.severity())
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
        let subject = Subject::Skill(entry.name.clone());
        each.flat_map(|(name, policy)| {
            let broken = policy.broken(entry, findings);
            policy.violations(name, &subject, broken, &today)
        })
        .collect()
    }

    /// The rules for sources and agents count for plugins too, since a plugin
    /// can bring skills.
    pub fn check_plugin(
        &self,
        name: &str,
        agent: &str,
        source: &str,
        fixed: bool,
        signs: &[prowess_plugins::Sign],
    ) -> Vec<Violation> {
        let today = today();
        let subject = Subject::Plugin(name.into());
        let mut violations = Vec::new();
        for (policy, rules) in &self.0 {
            let mut broken: Vec<(&str, String)> = rules.broken_source(source);
            broken.extend(rules.broken_agents(std::iter::once(agent), "plugins"));
            if rules.pin && !fixed {
                broken.push(("pin", "its marketplace names no commit for it".into()));
            }
            for sign in signs.iter().filter(|s| reaches(rules.fail_on, s.severity)) {
                let severity = sign.severity.label();
                broken.push((
                    &sign.rule,
                    format!("{severity}: {} ({})", sign.title, sign.place),
                ));
            }
            violations.extend(rules.violations(policy, &subject, broken, &today));
        }
        violations
    }

    pub fn check_server(
        &self,
        name: &str,
        link: &Link,
        findings: &[prowess_servers::Finding],
    ) -> Vec<Violation> {
        let today = today();
        let subject = Subject::Server(name.into());
        let mut violations = Vec::new();
        for (policy, rules) in &self.0 {
            let servers = rules.servers.as_ref();
            let broken = servers.map(|servers| servers.broken(link, findings));
            violations.extend(rules.violations(
                policy,
                &subject,
                broken.unwrap_or_default(),
                &today,
            ));
        }
        violations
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

/// `owner/repo` means GitHub, as everywhere else.
fn matches(pattern: &str, source: &str) -> bool {
    let known = ["github:", "gitlab:", "git:", "web:", "path:"];
    let pattern = pattern.to_ascii_lowercase();
    let pattern = if pattern == "*" || known.iter().any(|kind| pattern.starts_with(kind)) {
        pattern
    } else {
        format!("github:{pattern}")
    };
    glob(&pattern, source)
}

const SERVER_KINDS: &[&str] = &[
    "https://", "http://", "npm:", "pypi:", "nuget:", "docker:", "command:",
];

/// Whether `pattern` means the server that `Link::identity` calls `what`.
///
/// Host and path are compared on their own, so that `https://*.a.com/*` does
/// not fit `https://evil.com/.a.com/`.
fn names_server(pattern: &str, what: &str) -> bool {
    let pattern = pattern.to_lowercase();
    if pattern == "*" {
        return true;
    }
    let (Some((kind, wanted)), Some((scheme, address))) =
        (pattern.split_once("://"), what.split_once("://"))
    else {
        return glob(&pattern, what);
    };
    if what.starts_with("command:") || pattern.starts_with("command:") {
        return glob(&pattern, what);
    }
    let split = |text: &str| {
        // Some programs read `\` as `/`.
        let end = text.find(['/', '\\', '?', '#']).unwrap_or(text.len());
        let (host, path) = text.split_at(end);
        // What comes before an `@` is a user, not the host.
        let host = host.rsplit('@').next().unwrap_or(host);
        (host.to_string(), path.to_string())
    };
    let ((host, path), (real_host, real_path)) = (split(wanted), split(address));
    let path = if path.is_empty() { "*" } else { &path };
    // A host with a variable in it can be any host.
    kind == scheme
        && !real_host.contains(['$', '{'])
        && glob(&host, &real_host)
        && (glob(path, &real_path) || (path == "/*" && real_path.is_empty()))
}

/// `*` stands for any text.
fn glob(pattern: &str, source: &str) -> bool {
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

/// The time in UTC, as `2026-01-31T12:00:00Z`.
pub fn now() -> String {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    let seconds = elapsed.map_or(0, |elapsed| elapsed.as_secs());
    let (day, rest) = (date_of(seconds / 86_400), seconds % 86_400);
    let (hour, minute, second) = (rest / 3600, rest / 60 % 60, rest % 60);
    format!("{day}T{hour:02}:{minute:02}:{second:02}Z")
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
        let subject = Subject::Skill(entry.name.clone());
        let broken = policy.broken(entry, &[]);
        let found = policy.violations("project", &subject, broken, "2026-06-15");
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
    fn servers_are_told_apart() {
        for (pattern, what) in [
            ("*", "command:anything"),
            ("npm:@Our/*", "npm:@our/tool"),
            ("https://mcp.a.example", "https://mcp.a.example/mcp"),
            ("https://*.a.example/*", "https://mcp.a.example/x/y"),
            ("https://mcp.a.example/*", "https://mcp.a.example"),
            ("command:node ./tools/*", "command:node ./tools/a.js"),
        ] {
            assert!(names_server(pattern, what), "{pattern} {what}");
        }
        for (pattern, what) in [
            ("npm:@our/*", "npm:@ours/tool"),
            ("npm:tool", "pypi:tool"),
            ("https://*.a.example/*", "https://evil.example/.a.example/"),
            ("https://*.a.example/*", "https://evil.example\\.a.example/"),
            ("https://*.a.example/*", "https://evil.example?.a.example/"),
            ("https://*.a.example/*", "https://x.a.example@evil.example/"),
            ("https://*.a.example/*", "https://${host}.a.example/"),
            ("https://a.example/*", "http://a.example/x"),
            ("https://a.example/*", "command:curl https://a.example/x"),
        ] {
            assert!(!names_server(pattern, what), "{pattern} {what}");
        }
    }

    #[test]
    fn server_rules_and_exceptions() {
        let text = "[servers]\nallow = [\"npm:@our/*\"]\npin = true\n[[exceptions]]\nserver = \"old\"\nrule = \"pin\"\nreason = \"r\"\nexpires = \"2999-01-01\"";
        let policies = Policies(vec![("project", read(text, Path::new("p")).unwrap())]);
        let link = |package: &str| Link::Local {
            command: "npx".into(),
            args: vec![package.into()],
            env: Default::default(),
            cwd: None,
        };
        let rules = |name: &str, package: &str| -> Vec<String> {
            let found = policies.check_server(name, &link(package), &[]);
            found.into_iter().map(|violation| violation.rule).collect()
        };
        assert!(rules("new", "@our/a@1.0.0").is_empty());
        assert_eq!(rules("new", "@our/a"), ["pin"]);
        assert!(rules("old", "@our/a").is_empty());
        assert_eq!(rules("old", "@other/a"), ["source"]);
        for bad in [
            "[servers]\nallow = [\"our/*\"]",
            "[servers]\nalow = []",
            "[[exceptions]]\nrule = \"pin\"\nreason = \"r\"\nexpires = \"2999-01-01\"",
        ] {
            assert!(read(bad, Path::new("p")).is_err(), "{bad}");
        }
    }

    #[test]
    fn dates() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(19_782), "2024-02-29");
        assert_eq!(date_of(20_088), "2024-12-31");
        assert_eq!(date_of(20_089), "2025-01-01");
    }
}
