// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Parses `owner/repo/skill@ref` and its relatives.

use crate::http::is_loopback;
use crate::web::check_host;
use prowess_core::check_relative_path;
use semver::VersionReq;
use std::fmt;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("cannot use `{input}` as a source: {reason}")]
pub struct SpecError {
    pub input: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// `shorthand` is `github:owner/repo` or similar, when there is one.
    Git {
        url: String,
        shorthand: Option<String>,
    },
    /// A website with a list of skills. The host, and a port if needed.
    Web(String),
    Local(PathBuf),
}

/// What the user asked for, before it is resolved to a commit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Requested {
    #[default]
    Default,
    Commit(String),
    Range(VersionReq),
    /// A tag or a branch. Which one is only known after asking the remote.
    Ref(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSpec {
    pub origin: Origin,
    /// A skill name or a path inside the source.
    pub skill: Option<String>,
    pub requested: Requested,
}

impl fmt::Display for Requested {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Default => Ok(()),
            Self::Commit(text) | Self::Ref(text) => f.write_str(text),
            Self::Range(range) => write!(f, "{range}"),
        }
    }
}

impl Requested {
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.is_empty() {
            return Err("the part after `@` or `#` is empty".into());
        }
        if text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(Self::Commit(text.to_ascii_lowercase()));
        }
        if text.starts_with(['^', '~', '>', '<', '=']) {
            return VersionReq::parse(text)
                .map(Self::Range)
                .map_err(|error| format!("`{text}` is not a version range: {error}"));
        }
        // The characters git forbids in ref names, plus a leading dash, which
        // git would read as an option.
        let bad = text.starts_with(['-', '/', '.'])
            || text.ends_with(['/', '.'])
            || text.contains("..")
            || text.contains("@{")
            || text
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || "~^:?*[\\".contains(c));
        if bad {
            return Err(format!("`{text}` is not a valid tag or branch name"));
        }
        Ok(Self::Ref(text.to_string()))
    }

    /// True when the same request always means the same commit.
    pub fn is_immutable(&self) -> bool {
        matches!(self, Self::Commit(_))
    }
}

impl Origin {
    /// Stable text for the lockfile. [`Origin::from_id`] reverses it.
    pub fn id(&self) -> String {
        match self {
            Self::Git {
                shorthand: Some(short),
                ..
            } => short.clone(),
            Self::Git { url, .. } => format!("git:{url}"),
            Self::Web(host) => format!("web:{host}"),
            Self::Local(path) => format!("path:{}", path.to_string_lossy().replace('\\', "/")),
        }
    }

    /// On this computer, so it means something else on another one.
    pub fn is_local(&self) -> bool {
        match self {
            Self::Local(_) => true,
            Self::Git { url, .. } => url.starts_with("file:"),
            Self::Web(host) => is_loopback(host),
        }
    }

    /// A file with skills in it, not a folder.
    pub fn is_archive(&self) -> bool {
        let Self::Local(path) = self else {
            return false;
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let name = name.to_lowercase();
        let ends = [".zip", ".skill", ".tar.gz", ".tgz"];
        ends.iter().any(|end| name.ends_with(end))
    }

    /// `base` anchors relative local paths.
    pub fn from_id(id: &str, base: &Path) -> Result<Self, SpecError> {
        let fail = |reason: &str| SpecError {
            input: id.into(),
            reason: reason.into(),
        };
        let (kind, rest) = id
            .split_once(':')
            .ok_or_else(|| fail("the source type is missing"))?;
        match kind {
            "github" | "gitlab" => host_origin(kind, rest).map_err(|reason| fail(&reason)),
            "git" => {
                check_url(rest).map_err(|reason| fail(&reason))?;
                Ok(Self::Git {
                    url: rest.into(),
                    shorthand: None,
                })
            }
            "web" => {
                check_host(rest).map_err(|reason| fail(&reason))?;
                Ok(Self::Web(rest.into()))
            }
            "path" => Ok(Self::Local(base.join(rest))),
            _ => Err(fail("the source type is not supported")),
        }
    }
}

impl SourceSpec {
    /// Existing folders must be written as paths (`./x`, `../x`, `/x`, `C:\x`),
    /// so a repository name can never silently mean a local folder.
    pub fn parse(input: &str) -> Result<Self, SpecError> {
        let input = input.trim();
        parse(input).map_err(|reason| SpecError {
            input: redact(input),
            reason,
        })
    }
}

fn parse(input: &str) -> Result<SourceSpec, String> {
    if input.is_empty() {
        return Err("it is empty".into());
    }
    if input.starts_with('-') || input.chars().any(char::is_control) {
        return Err("it starts with `-` or contains control characters".into());
    }
    if is_local(input) {
        return Ok(SourceSpec {
            origin: Origin::Local(PathBuf::from(input)),
            skill: None,
            requested: Requested::Default,
        });
    }
    if input.contains("://") || is_scp(input) {
        return parse_url(input);
    }
    if let Some(rest) = input.strip_prefix("web:") {
        return parse_web(rest);
    }
    let (kind, rest) = match input.split_once(':') {
        Some((kind @ ("github" | "gitlab"), rest)) => (kind, rest),
        Some(_) => return Err("the prefix before `:` is not known; use a full URL".into()),
        None => ("github", input),
    };
    let (path, requested) = split_ref(rest, &['@', '#'])?;
    let mut parts = path.splitn(3, '/');
    let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
        return Err("use owner/repository, a git URL, or a path such as ./my-skill".into());
    };
    Ok(SourceSpec {
        origin: host_origin(kind, &format!("{owner}/{repo}"))?,
        skill: parts.next().map(clean_skill).transpose()?,
        requested,
    })
}

fn parse_web(input: &str) -> Result<SourceSpec, String> {
    if input.contains(['@', '#']) {
        return Err("a website offers only its newest version, so none can be chosen".into());
    }
    let (host, skill) = input.split_once('/').unwrap_or((input, ""));
    let host = host.to_ascii_lowercase();
    check_host(&host)?;
    Ok(SourceSpec {
        origin: Origin::Web(host),
        skill: (!skill.is_empty())
            .then(|| clean_skill(skill))
            .transpose()?,
        requested: Requested::Default,
    })
}

fn is_local(input: &str) -> bool {
    let bytes = input.as_bytes();
    input == "."
        || input == ".."
        || ["./", "../", ".\\", "..\\", "/", "\\"]
            .iter()
            .any(|p| input.starts_with(p))
        || (bytes.len() > 2
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'\\' | b'/'))
}

/// `git@host:path`, the form SSH users paste.
fn is_scp(input: &str) -> bool {
    input
        .split_once(':')
        .is_some_and(|(host, path)| host.contains('@') && !host.contains('/') && !path.is_empty())
}

fn split_ref<'a>(text: &'a str, marks: &[char]) -> Result<(&'a str, Requested), String> {
    match text.rfind(marks) {
        Some(at) => Ok((&text[..at], Requested::parse(&text[at + 1..])?)),
        None => Ok((text, Requested::Default)),
    }
}

fn clean_skill(skill: &str) -> Result<String, String> {
    let skill = skill.trim_matches('/');
    let skill = skill.strip_suffix("/SKILL.md").unwrap_or(skill);
    check_relative_path(skill).map_err(|error| error.to_string())?;
    Ok(skill.to_string())
}

fn host_origin(kind: &str, path: &str) -> Result<Origin, String> {
    let path = path.strip_suffix(".git").unwrap_or(path);
    let good = |part: &str| {
        !part.is_empty()
            && !part.starts_with(['.', '-'])
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    let count = path.split('/').count();
    if !path.split('/').all(good) || count < 2 || (kind == "github" && count != 2) {
        return Err(format!("`{path}` is not an owner/repository name"));
    }
    Ok(Origin::Git {
        url: format!("https://{kind}.com/{path}.git"),
        shorthand: Some(format!("{kind}:{path}")),
    })
}

fn parse_url(input: &str) -> Result<SourceSpec, String> {
    let (url, requested) = split_ref(input, &['#'])?;
    check_url(url)?;
    let url = url.trim_end_matches('/');
    for kind in ["github", "gitlab"] {
        let Some(path) = url
            .strip_prefix(&format!("https://{kind}.com/"))
            .or_else(|| url.strip_prefix(&format!("https://www.{kind}.com/")))
        else {
            continue;
        };
        let tree = if kind == "github" {
            "/tree/"
        } else {
            "/-/tree/"
        };
        let blob = tree.replace("tree", "blob");
        let Some((repo, rest)) = path
            .split_once(tree)
            .or_else(|| path.split_once(blob.as_str()))
        else {
            return Ok(SourceSpec {
                origin: host_origin(kind, path)?,
                skill: None,
                requested,
            });
        };
        if requested != Requested::Default {
            return Err("the version is given twice, in the path and after `#`".into());
        }
        // A branch name may contain `/`, which the URL cannot express. The
        // first part is taken as the ref; `#ref` covers the rest.
        let (reference, folder) = rest.split_once('/').unwrap_or((rest, ""));
        return Ok(SourceSpec {
            origin: host_origin(kind, repo)?,
            skill: (!folder.is_empty())
                .then(|| clean_skill(folder))
                .transpose()?,
            requested: Requested::parse(reference)?,
        });
    }
    Ok(SourceSpec {
        origin: Origin::Git {
            url: url.to_string(),
            shorthand: None,
        },
        skill: None,
        requested,
    })
}

/// The transports git is also told to accept in `git.rs`.
fn check_url(url: &str) -> Result<(), String> {
    if url.starts_with('-') || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("the URL starts with `-` or contains spaces".into());
    }
    if is_scp(url) && !url.contains("://") {
        return if url.starts_with('-') {
            Err("invalid host".into())
        } else {
            Ok(())
        };
    }
    let (scheme, rest) = url.split_once("://").ok_or("it is not a URL")?;
    let host = rest.split('/').next().unwrap_or_default();
    match scheme {
        "https" if host.contains('@') => {
            Err("it contains a user name or password; use a git credential helper".into())
        }
        "https" | "ssh" if host.is_empty() || host.starts_with('-') => {
            Err("the host is invalid".into())
        }
        "ssh"
            if host
                .split('@')
                .next()
                .is_some_and(|user| host.contains('@') && user.contains(':')) =>
        {
            Err("it contains a password; use an SSH key".into())
        }
        "https" | "ssh" | "file" => Ok(()),
        "http" | "git" => Err(format!("`{scheme}://` is not encrypted; use https or ssh")),
        _ => Err(format!("`{scheme}://` is not supported; use https or ssh")),
    }
}

/// Error messages end up in logs, so they must not repeat a password.
fn redact(input: &str) -> String {
    match input.split_once("://") {
        Some((scheme, rest)) => match rest.split_once('@') {
            Some((user, host)) if !user.contains('/') => format!("{scheme}://***@{host}"),
            _ => input.into(),
        },
        None => input.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(input: &str) -> (String, Option<String>, String) {
        let spec = SourceSpec::parse(input).unwrap();
        (spec.origin.id(), spec.skill, spec.requested.to_string())
    }

    #[test]
    fn accepted_forms() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        for (input, id, skill, requested) in [
            ("o/r", "github:o/r", None, ""),
            ("github:o/r", "github:o/r", None, ""),
            ("o/r/pdf", "github:o/r", Some("pdf"), ""),
            (
                "o/r/skills/pdf@v1.2.0",
                "github:o/r",
                Some("skills/pdf"),
                "v1.2.0",
            ),
            ("o/r@^1.2", "github:o/r", None, "^1.2"),
            ("o/r#feature/x", "github:o/r", None, "feature/x"),
            (&format!("o/r@{sha}"), "github:o/r", None, sha),
            ("gitlab:g/r", "gitlab:g/r", None, ""),
            ("https://github.com/o/r", "github:o/r", None, ""),
            ("https://github.com/o/r.git/", "github:o/r", None, ""),
            (
                "https://github.com/o/r/tree/main/skills/pdf",
                "github:o/r",
                Some("skills/pdf"),
                "main",
            ),
            (
                "https://github.com/o/r/blob/main/a/SKILL.md",
                "github:o/r",
                Some("a"),
                "main",
            ),
            (
                "https://gitlab.com/g/s/r/-/tree/v1/a",
                "gitlab:g/s/r",
                Some("a"),
                "v1",
            ),
            (
                "https://git.example.com/a/b.git#v2",
                "git:https://git.example.com/a/b.git",
                None,
                "v2",
            ),
            (
                "git@github.com:o/r.git",
                "git:git@github.com:o/r.git",
                None,
                "",
            ),
            ("ssh://git@host/r", "git:ssh://git@host/r", None, ""),
            ("./x", "path:./x", None, ""),
            ("C:\\x\\y", "path:C:/x/y", None, ""),
        ] {
            assert_eq!(
                summary(input),
                (
                    id.to_string(),
                    skill.map(String::from),
                    requested.to_string()
                ),
                "{input}"
            );
        }
    }

    #[test]
    fn rejected_forms() {
        for input in [
            "",
            "react",
            "-x/y",
            "o/r@",
            "o/r@-x",
            "o/r@a..b",
            "o/r@^x",
            "o/..",
            "o/r/../x",
            "npm:x/y",
            "http://github.com/o/r",
            "git://h/r",
            "ext::sh -c x",
            "https://-oProxyCommand=x/r",
            "https://user:pw@host/r",
            "https://",
            "ssh://-oX/r",
            "https://github.com/o/r/tree/main#v1",
        ] {
            assert!(SourceSpec::parse(input).is_err(), "{input:?} was accepted");
        }
    }

    #[test]
    fn errors_do_not_repeat_passwords() {
        let error = SourceSpec::parse("https://user:hunter2@host/r").unwrap_err();
        assert!(!error.to_string().contains("hunter2"), "{error}");
    }

    #[test]
    fn ids_round_trip() {
        for input in [
            "o/r",
            "gitlab:g/s/r",
            "git@h:o/r.git",
            "https://h.example/x",
        ] {
            let origin = SourceSpec::parse(input).unwrap().origin;
            assert_eq!(
                Origin::from_id(&origin.id(), Path::new("/b")).unwrap(),
                origin
            );
        }
        assert!(Origin::from_id("git:ext::sh", Path::new("")).is_err());
    }
}
