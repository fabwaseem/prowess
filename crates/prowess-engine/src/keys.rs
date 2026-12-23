// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Keys of servers in the safe of the operating system: the Credential
//! Manager of Windows, the Keychain of macOS, the Secret Service of Linux.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use crate::servers::Place;
use prowess_agents::{Agent, Scope, find_program};
use prowess_servers::{Entry, File, Guarded, Link, Value, own_programs};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SERVICE: &str = "Prowess";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum KeysTo {
    Safe,
    File,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeysStep {
    pub agent: &'static str,
    pub path: PathBuf,
    /// Names, never values.
    pub names: Vec<String>,
    #[serde(skip)]
    place: Place,
    /// The server as it is now.
    #[serde(skip)]
    link: Link,
}

/// What would happen. Nothing has been written yet.
#[derive(Debug, Clone, Serialize)]
pub struct KeysPlan {
    pub name: String,
    pub to: KeysTo,
    pub steps: Vec<KeysStep>,
}

/// Keys that Prowess has put into the safe, without the keys themselves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptKeys {
    pub place: String,
    pub server: String,
    pub names: Vec<String>,
    /// Seconds since 1970.
    pub since: u64,
}

fn failed(error: &keyring::Error) -> EngineError {
    EngineError::Safe(match error {
        keyring::Error::NoDefaultStore => {
            "none is running. On Linux, GNOME Keyring and KWallet are such safes".into()
        }
        error => error.to_string(),
    })
}

/// A file instead of the safe, so that tests leave the real one alone. Not in
/// what people get.
#[cfg(debug_assertions)]
fn stand_in() -> Option<PathBuf> {
    std::env::var_os("PROWESS_TEST_SAFE").map(PathBuf::from)
}

#[cfg(debug_assertions)]
fn stood_in<T>(file: &std::path::Path, work: impl FnOnce(&mut BTreeMap<String, String>) -> T) -> T {
    let text = std::fs::read(file).unwrap_or_default();
    let mut all = serde_json::from_slice(&text).unwrap_or_default();
    let done = work(&mut all);
    let text = serde_json::to_vec(&all).expect("only text");
    std::fs::write(file, text).expect("a file for the test");
    done
}

fn put(user: &str, value: &str) -> Result<(), EngineError> {
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in() {
        stood_in(&file, |all| all.insert(user.into(), value.into()));
        return Ok(());
    }
    let entry = keyring::Entry::new(SERVICE, user).map_err(|error| failed(&error))?;
    entry.set_password(value).map_err(|error| failed(&error))?;
    // It is about to be deleted everywhere else.
    if entry.get_password().map_err(|error| failed(&error))? == value {
        Ok(())
    } else {
        delete(user)?;
        Err(EngineError::Safe("it gave back something else".into()))
    }
}

fn get(user: &str) -> Result<String, EngineError> {
    let gone = || EngineError::KeyGone(user.into());
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in() {
        return stood_in(&file, |all| all.get(user).cloned()).ok_or_else(gone);
    }
    let entry = keyring::Entry::new(SERVICE, user).map_err(|error| failed(&error))?;
    entry.get_password().map_err(|error| match error {
        keyring::Error::NoEntry => gone(),
        error => failed(&error),
    })
}

fn delete(user: &str) -> Result<(), EngineError> {
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in() {
        stood_in(&file, |all| all.remove(user));
        return Ok(());
    }
    let entry = keyring::Entry::new(SERVICE, user).map_err(|error| failed(&error))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(failed(&error)),
    }
}

fn user(place: &str, name: &str) -> String {
    format!("{place}/{name}")
}

fn delete_all(keys: &Guarded) -> Result<(), EngineError> {
    let mut names = keys.names.iter();
    names.try_for_each(|name| delete(&user(&keys.place, name)))
}

fn link_of(file: &File, name: &str) -> Option<Link> {
    let mut entries = file.entries().into_iter();
    let entry: Entry = entries.find(|entry| entry.name == name)?;
    entry.link.ok()
}

impl Engine {
    /// The command that an agent can start at any time. An `AppImage` is in
    /// another folder each time, so what is in it cannot be used.
    fn starter(&self) -> Option<PathBuf> {
        let real = |path: &PathBuf| std::fs::canonicalize(path).ok();
        let programs = own_programs();
        let moves = std::env::var_os("APPIMAGE").is_some();
        let known = find_program(&self.env, "prowess");
        let first = programs.first().filter(|_| !moves);
        // The way a terminal finds it stays the same after an update.
        let same = known.clone().filter(|known| {
            let known = real(known);
            known.is_some() && known == first.and_then(real)
        });
        same.or_else(|| first.cloned()).or(known)
    }

    /// Works out which files change. The keys of a website cannot be kept
    /// there: the agent itself sends them.
    pub fn plan_keys(
        &self,
        context: &ScopeContext,
        name: &str,
        to: KeysTo,
        agents: &[&'static Agent],
    ) -> Result<KeysPlan, EngineError> {
        let mut steps = Vec::new();
        let mut known = false;
        for agent in agents {
            for place in self.server_places(context, agent.id)? {
                let Some(file) = place.read()? else { continue };
                known |= file.raw(name).is_some();
                let Some(link) = link_of(&file, name) else {
                    continue;
                };
                let names = match to {
                    KeysTo::Safe if link.guarded().is_some() => continue,
                    KeysTo::Safe => link.open_keys(),
                    KeysTo::File => link.guarded().map_or_else(Vec::new, |keys| keys.names),
                };
                let is_new = steps.iter().all(|step: &KeysStep| step.place != place);
                if !names.is_empty() && is_new {
                    steps.push(KeysStep {
                        agent: agent.id,
                        path: place.path.clone(),
                        names,
                        place,
                        link,
                    });
                }
            }
        }
        if !known {
            return Err(EngineError::NoSuchServer(name.into()));
        }
        Ok(KeysPlan {
            name: name.into(),
            to,
            steps,
        })
    }

    pub fn apply_keys(&self, context: &ScopeContext, plan: &KeysPlan) -> Result<(), EngineError> {
        let _guard = context.acquire()?;
        // The list of what is in the safe is the same for all projects.
        let account = (context.scope == Scope::Project).then(|| self.user());
        let _list = account.map(|account| account.acquire()).transpose()?;
        match plan.to {
            KeysTo::Safe => self.keys_to_safe(context, plan),
            KeysTo::File => self.keys_to_file(context, plan),
        }
    }

    fn keys_to_safe(&self, context: &ScopeContext, plan: &KeysPlan) -> Result<(), EngineError> {
        let starter = self.starter().ok_or(EngineError::NoStarter)?;
        let starter = starter.to_string_lossy();
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let since = since.unwrap_or_default();
        let mut kept = self.kept_keys()?;
        let first = kept.len();
        // Agents with the same keys share a place.
        let mut places: Vec<(BTreeMap<String, String>, Guarded)> = Vec::new();
        let mut links = Vec::new();
        for step in &plan.steps {
            let Link::Local { env, .. } = &step.link else {
                continue;
            };
            let value = |name: &String| Some((name.clone(), env.get(name)?.expose().to_owned()));
            let values: BTreeMap<_, _> = step.names.iter().filter_map(value).collect();
            let known = places.iter().find(|(known, _)| *known == values);
            let keys = if let Some((_, keys)) = known {
                keys.clone()
            } else {
                let number = since.as_millis() + places.len() as u128;
                let keys = Guarded {
                    place: format!("{}-{number:x}", plan.name),
                    names: step.names.clone(),
                };
                places.push((values, keys.clone()));
                keys
            };
            links.push((step, step.link.guarded_by(&starter, &keys)));
        }
        kept.extend(places.iter().map(|(_, keys)| KeptKeys {
            place: keys.place.clone(),
            server: plan.name.clone(),
            names: keys.names.clone(),
            since: since.as_secs(),
        }));
        // Written down first, so that nothing is ever in there unknown.
        self.write_kept_keys(&kept)?;
        let mut stored = Vec::new();
        let mut put_all = || {
            for (values, keys) in &places {
                for (name, value) in values {
                    let user = user(&keys.place, name);
                    put(&user, value)?;
                    stored.push(user);
                }
            }
            write(context, &plan.name, &links)
        };
        if let Err(error) = put_all() {
            if stored.iter().all(|user| delete(user).is_ok()) {
                kept.truncate(first);
                self.write_kept_keys(&kept)?;
            }
            return Err(error);
        }
        let secret = places.iter().flat_map(|(values, _)| values.values());
        let secret: Vec<&str> = secret.map(String::as_str).collect();
        self.forget_changes_with(context, &secret)
    }

    fn keys_to_file(&self, context: &ScopeContext, plan: &KeysPlan) -> Result<(), EngineError> {
        let mut links = Vec::new();
        for step in &plan.steps {
            let mut link = step.link.itself().into_owned();
            let Some(keys) = step.link.guarded() else {
                continue;
            };
            if let Link::Local { env, .. } = &mut link {
                for name in &keys.names {
                    env.insert(name.clone(), Value::new(get(&user(&keys.place, name))?));
                }
            }
            links.push((step, link));
        }
        // They stay in the safe: another project may use them.
        write(context, &plan.name, &links)
    }

    /// What Prowess has put into the safe, the oldest first.
    pub fn kept_keys(&self) -> Result<Vec<KeptKeys>, EngineError> {
        let path = self.home.join("keys.json");
        let text = match std::fs::read(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error).at("read", &path),
        };
        serde_json::from_slice(&text)
            .map_err(std::io::Error::from)
            .at("understand", &path)
    }

    fn write_kept_keys(&self, kept: &[KeptKeys]) -> Result<(), EngineError> {
        let text = serde_json::to_vec_pretty(kept).expect("only text and numbers");
        write_atomic(&self.home.join("keys.json"), &text)
    }

    /// Deletes keys from the safe for good.
    pub fn forget_keys(&self, place: &str) -> Result<KeptKeys, EngineError> {
        let _guard = self.user().acquire()?;
        let mut kept = self.kept_keys()?;
        let at = kept.iter().position(|keys| keys.place == place);
        let keys = kept.remove(at.ok_or_else(|| EngineError::KeyGone(place.into()))?);
        delete_all(&Guarded {
            place: keys.place.clone(),
            names: keys.names.clone(),
        })?;
        self.write_kept_keys(&kept)?;
        Ok(keys)
    }

    /// The program of a server, ready to be started with its keys. Agents may
    /// leave out most variables, so nothing here depends on where Prowess
    /// keeps its own files.
    pub fn with_keys(
        &self,
        place: &str,
        names: &[String],
        program: &str,
        args: &[OsString],
    ) -> Result<Command, EngineError> {
        let is_path = program.contains(['/', '\\']);
        let found = if is_path {
            Some(PathBuf::from(program))
        } else {
            find_program(&self.env, program)
        };
        let found = found.ok_or_else(|| EngineError::NoProgram(program.into()))?;
        let mut command = Command::new(found);
        command.args(args);
        for name in names {
            command.env(name, get(&user(place, name))?);
        }
        Ok(command)
    }
}

fn write(
    context: &ScopeContext,
    name: &str,
    links: &[(&KeysStep, Link)],
) -> Result<(), EngineError> {
    let mut done: Vec<(&KeysStep, &Link)> = Vec::new();
    let change = |step: &KeysStep, from: &Link, to: &Link| {
        let file = step.place.read()?;
        let gone = || EngineError::Stale(step.path.display().to_string());
        let file = file.ok_or_else(gone)?;
        if link_of(&file, name).as_ref() != Some(from) {
            return Err(gone());
        }
        let is_own = context.scope == Scope::User || step.place.is_private();
        let raw = file.raw(name);
        let edit = |file: &File| file.relink(name, to);
        step.place.change(name, raw.as_ref(), edit, is_own)?;
        Ok(())
    };
    for (step, link) in links {
        if let Err(error) = change(step, &step.link, link) {
            for (step, link) in done.into_iter().rev() {
                if let Err(second) = change(step, link, &step.link) {
                    return Err(EngineError::RollbackFailed(
                        Box::new(error),
                        Box::new(second),
                    ));
                }
            }
            return Err(error);
        }
        done.push((step, link));
    }
    Ok(())
}
