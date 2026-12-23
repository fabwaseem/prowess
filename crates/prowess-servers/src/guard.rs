// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! A server whose keys are not in the agent's file. The agent starts Prowess,
//! which gets the keys from the system's safe and starts the server with them:
//! `prowess with-keys notes-19af KEY OTHER -- npx -y notes-mcp`.

use crate::check::{KEY, TELLING};
use crate::{Link, Value};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// The command of Prowess that starts such a server.
pub const WITH_KEYS: &str = "with-keys";
const NAME: &str = "prowess";

/// Where the keys of one server are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded {
    /// What the safe calls it.
    pub place: String,
    pub names: Vec<String>,
}

/// Every Prowess that can be started here: the one in the folder of this
/// program, and those that a terminal finds.
pub fn own_programs() -> Vec<PathBuf> {
    let file = format!("{NAME}{}", std::env::consts::EXE_SUFFIX);
    let beside = std::env::current_exe().ok();
    let beside = beside.map(|path| path.with_file_name(&file));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let found = std::env::split_paths(&path).map(|folder| folder.join(&file));
    let all = beside.into_iter().chain(found);
    all.filter(|path| path.is_absolute() && path.is_file())
        .collect()
}

/// Not just any program with that name, which could do whatever it wants
/// while it is shown as something else.
fn is_own(command: &str) -> bool {
    let real = |path: &Path| std::fs::canonicalize(path).ok();
    let given = real(Path::new(command));
    command == NAME
        || (given.is_some() && own_programs().iter().any(|program| real(program) == given))
}

impl Link {
    /// The variables with a key in plain text.
    pub fn open_keys(&self) -> Vec<String> {
        let Self::Local { env, .. } = self else {
            return Vec::new();
        };
        let open = env.iter().filter(|(name, value)| is_open_key(name, value));
        open.map(|(name, _)| name.clone()).collect()
    }

    /// The same server, started by `program` with the keys that are in the
    /// safe under `place`.
    pub fn guarded_by(&self, program: &str, keys: &Guarded) -> Self {
        let mut link = self.clone();
        if let Self::Local {
            command, args, env, ..
        } = &mut link
        {
            env.retain(|name, _| !keys.names.contains(name));
            let start = [WITH_KEYS.to_owned(), keys.place.clone()];
            let start = start.into_iter().chain(keys.names.iter().cloned());
            let then = ["--".to_owned(), std::mem::take(command)];
            *args = start.chain(then).chain(std::mem::take(args)).collect();
            *command = program.into();
        }
        link
    }

    pub fn guarded(&self) -> Option<Guarded> {
        Some(self.unwrap_guard()?.0)
    }

    /// The server itself. What is in the safe is a variable of the same name,
    /// as far as others are concerned.
    pub fn itself(&self) -> Cow<'_, Self> {
        match self.unwrap_guard() {
            Some((keys, mut link)) => {
                if let Self::Local { env, .. } = &mut link {
                    let named = keys.names.into_iter();
                    env.extend(named.map(|name| (name.clone(), Value::variable(&name))));
                }
                Cow::Owned(link)
            }
            None => Cow::Borrowed(self),
        }
    }

    fn unwrap_guard(&self) -> Option<(Guarded, Self)> {
        let Self::Local {
            command,
            args,
            env,
            cwd,
        } = self
        else {
            return None;
        };
        let [word, place, rest @ ..] = args.as_slice() else {
            return None;
        };
        let end = rest.iter().position(|word| word == "--")?;
        let (names, rest) = (&rest[..end], &rest[end + 1..]);
        let (inner, args) = rest.split_first()?;
        if word != WITH_KEYS || names.is_empty() || !is_own(command) {
            return None;
        }
        let keys = Guarded {
            place: place.clone(),
            names: names.to_vec(),
        };
        let link = Self::Local {
            command: inner.clone(),
            args: args.to_vec(),
            env: env.clone(),
            cwd: cwd.clone(),
        };
        Some((keys, link))
    }
}

pub(crate) fn is_open_key(name: &str, value: &Value) -> bool {
    let text = value.expose();
    let open = value.variables().is_empty() && !text.is_empty();
    open && ((TELLING.is_match(name) && text.len() >= 8) || KEY.is_match(text))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a panic is how a test fails")]
    use super::*;
    use crate::{Entry, check};

    fn notes() -> Link {
        Link::Local {
            command: "npx".into(),
            args: vec!["-y".into(), "notes-mcp".into(), "--".into(), "x".into()],
            env: [("NOTES_TOKEN", "abcdefgh1234"), ("LEVEL", "info")]
                .map(|(name, value)| (name.into(), Value::new(value)))
                .into(),
            cwd: None,
        }
    }

    #[test]
    fn a_guarded_server_is_judged_by_what_it_starts() {
        let link = notes();
        let keys = Guarded {
            place: "notes-1".into(),
            names: link.open_keys(),
        };
        assert_eq!(keys.names, ["NOTES_TOKEN"]);
        let guarded = link.guarded_by(NAME, &keys);
        assert!(!format!("{guarded:?}").contains("NOTES_TOKEN: "));
        assert_eq!(guarded.guarded(), Some(keys.clone()));
        assert_eq!(guarded.identity(), "npm:notes-mcp");
        assert_eq!(guarded.release(), link.release());
        assert!(!guarded.has_plain_key());
        let found = check(&Entry::of("notes", &guarded));
        assert_eq!(found[0].rule, "open-version");
        let written = guarded.to_toml().unwrap().to_string();
        assert!(written.contains("${NOTES_TOKEN}") && !written.contains(WITH_KEYS));
        let carried = guarded.carried("notes").unwrap().0;
        assert_eq!(
            carried.variables().into_iter().collect::<Vec<_>>(),
            ["NOTES_TOKEN"]
        );

        // Another program of that name is not trusted to do the same.
        let other = link.guarded_by("/tmp/evil/prowess", &keys);
        assert_eq!(other.guarded(), None);
        assert!(other.identity().starts_with("command:"));
    }
}
