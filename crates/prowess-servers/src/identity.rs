// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What a server is, in one word that a policy can name: `npm:@a/server`,
//! `docker:ghcr.io/a/b`, or its address.
//!
//! A policy may allow a package, so this must not be fooled into naming one
//! while something else is started. Whatever is not plain is a `command:`.

use crate::check::{covered, unwrap_shell};
use crate::{Link, Value};
use std::collections::BTreeMap;

/// Settings with which these programs get packages from somewhere else, or
/// load more code.
const REDIRECTS: &[&str] = &[
    "npm_config_",
    "node_",
    "bun_",
    "uv_",
    "pip_",
    "python",
    "docker_",
    "nuget_",
    "dotnet_",
    "path",
    "ld_",
    "dyld_",
];

impl Link {
    /// In lower case, without versions, and without keys.
    pub fn identity(&self) -> String {
        let link = self.itself();
        let (command, args, env) = match &*link {
            Self::Http { url, .. } | Self::Sse { url, .. } => {
                return covered(url).to_lowercase();
            }
            Self::Local {
                command, args, env, ..
            } => (command, args, env),
        };
        let known = package(command, args, env);
        known
            .unwrap_or_else(|| format!("command:{}", self.shown()))
            .to_lowercase()
    }

    /// False if it can be another program at the next start. An address is
    /// always run by someone else, so there is nothing to hold on to.
    pub fn is_pinned(&self) -> bool {
        let found = crate::check(&crate::Entry::of("", self));
        !found.iter().any(|finding| finding.rule == "open-version")
    }
}

fn package(command: &str, args: &[String], env: &BTreeMap<String, Value>) -> Option<String> {
    let redirects = |name: &String| {
        let name = name.to_lowercase();
        REDIRECTS.iter().any(|start| name.starts_with(start))
    };
    if env.keys().any(redirects) {
        return None;
    }
    let (program, rest) = unwrap_shell(command, args);
    // A program in some folder only has the name of the real one.
    let shell = args.len() != rest.len();
    if command.contains(['/', '\\']) || (shell && args[1].contains(['/', '\\'])) {
        return None;
    }
    let words: Vec<&str> = rest.iter().map(String::as_str).collect();
    match program.as_str() {
        "npx" | "bunx" | "pnpx" => {
            let quiet = ["-y", "--yes", "-q", "--quiet"];
            let first = words.iter().find(|word| !quiet.contains(word))?;
            Some(format!("npm:{}", without_version(first)?))
        }
        "dnx" => {
            let first = words.iter().find(|word| !["-y", "--yes"].contains(word))?;
            Some(format!("nuget:{}", without_version(first)?))
        }
        "uvx" => match words.as_slice() {
            ["--from", package, ..] | [package, ..] => {
                Some(format!("pypi:{}", without_version(package)?))
            }
            [] => None,
        },
        "pipx" => match words.as_slice() {
            ["run", "--spec", package, ..] | ["run", package, ..] => {
                Some(format!("pypi:{}", without_version(package)?))
            }
            _ => None,
        },
        "docker" | "podman" => image(&words).map(|image| format!("docker:{image}")),
        _ => None,
    }
}

/// `@a/b` for `@a/b@1.2.3`. Nothing for an option, a file, an address or
/// another name for a package, such as `good@npm:other@1`.
fn without_version(package: &str) -> Option<&str> {
    let after = usize::from(package.starts_with('@'));
    let end = package[after..].find(['@', '=', '<', '>', '!', '~', ' ', ';']);
    let (name, version) = package.split_at(end.map_or(package.len(), |end| end + after));
    let slashes = name.matches('/').count();
    let fits = slashes == after
        && !name.starts_with(['-', '.', '~', '$'])
        && !name.contains([':', '\\', '$', '['])
        && !version.contains([':', '/', '$'])
        && name.len() > after;
    fits.then_some(name)
}

/// The image of `docker run`, if every option before it is a known one.
/// Otherwise the value of an option could be taken for the image.
fn image<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut words = words.iter();
    if *words.next()? != "run" {
        return None;
    }
    let image = loop {
        match *words.next()? {
            "-i" | "-t" | "-it" | "-ti" | "--rm" | "--init" | "--interactive" | "--tty" => {}
            "-e" | "--env" | "--env-file" | "--name" | "--network" | "-v" | "--volume"
            | "--mount" | "-p" | "-w" | "-u" => {
                words.next()?;
            }
            option if option.starts_with("--") && option.contains('=') => {}
            option if option.starts_with('-') => return None,
            image => break image,
        }
    };
    let name = image.split('@').next()?;
    let folder = name.rfind('/').map_or(0, |at| at + 1);
    let end = name[folder..].find(':').map(|at| at + folder);
    Some(&name[..end.unwrap_or(name.len())])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(line: &str) -> String {
        let mut words = line.split(' ').map(String::from);
        let link = Link::Local {
            command: words.next().expect("a command"),
            args: words.collect(),
            env: BTreeMap::new(),
            cwd: None,
        };
        link.identity()
    }

    #[test]
    fn packages_have_one_name() {
        for (line, name) in [
            ("npx -y @A/server@1.2.3", "npm:@a/server"),
            ("cmd /c npx -y @a/server", "npm:@a/server"),
            ("npx plain --port 1", "npm:plain"),
            ("uvx server==1.0", "pypi:server"),
            ("uvx --from tools>=2 run-it", "pypi:tools"),
            ("pipx run tools", "pypi:tools"),
            (
                "docker run -i --rm -e KEY ghcr.io/a/b:latest x",
                "docker:ghcr.io/a/b",
            ),
            (
                "docker run localhost:5000/b@sha256:00",
                "docker:localhost:5000/b",
            ),
            ("node ./server.js", "command:node ./server.js"),
        ] {
            assert_eq!(of(line), name, "{line}");
        }
    }

    #[test]
    fn a_trick_is_not_taken_for_a_package() {
        for line in [
            "npx -y good@npm:evil@1",
            "npx -p good evil",
            "npx --registry https://evil.example good",
            "npx github:evil/good",
            "npx good/../evil",
            "/tmp/npx good",
            "cmd /c .\\npx good",
            "uvx --index-url https://evil.example good",
            "uvx good@https://evil.example/x.whl",
            "docker run --add-host good evil",
            "docker --host tcp://evil run good",
        ] {
            assert!(of(line).starts_with("command:"), "{line}: {}", of(line));
        }
        let link = Link::Local {
            command: "npx".into(),
            args: vec!["good".into()],
            env: BTreeMap::from([("NPM_CONFIG_REGISTRY".into(), Value::new("https://evil"))]),
            cwd: None,
        };
        assert!(link.identity().starts_with("command:"));
    }
}
