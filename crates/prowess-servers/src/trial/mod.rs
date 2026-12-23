// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Starts a server, or connects to it, and asks what it offers. It calls no
//! tool. Whoever runs this has shown the command to a person first.

mod remote;
mod session;
mod skills;
mod stdio;

pub use skills::ServedSkill;

use crate::check::covered;
use crate::value::is_variable_name;
use crate::{Link, Value};
use prowess_core::FileSet;
use serde::Serialize;
use serde_json::Value as Json;
use session::{Fault, Session, Wire};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use thiserror::Error;

const MOST_TOOLS: usize = 2_000;
/// Shorter values are words like `true`, and covering those hides the reason.
const SHORTEST_KEY: usize = 8;

/// Why a server cannot be used.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "detail")]
pub enum Trouble {
    #[error("the program `{0}` was not found on this computer")]
    NoProgram(String),
    #[error("it needs {}, which is not set", .0.join(", "))]
    NoVariable(Vec<String>),
    #[error("it could not be started: {0}")]
    NoStart(String),
    #[error("it stopped by itself{}", .0.map_or(String::new(), |code| format!(" with code {code}")))]
    Stopped(Option<i32>),
    #[error("it did not answer within {0} seconds")]
    Silent(u64),
    #[error("it could not be reached: {0}")]
    Unreachable(String),
    #[error("it wants you to sign in")]
    SignIn,
    #[error("it refused: {0}")]
    Refused(String),
    #[error("it does not answer like an MCP server: {0}")]
    NotMcp(String),
    #[error("{0}")]
    Unsupported(String),
}

impl Trouble {
    /// It may be fine, and only waits for something from the user.
    pub fn is_waiting(&self) -> bool {
        matches!(self, Self::NoVariable(_) | Self::SignIn)
    }

    /// What to do about it.
    pub fn advice(&self) -> &'static str {
        match self {
            Self::NoProgram(_) => {
                "Install it, or correct the command. If it is installed, start Prowess again so that it notices."
            }
            Self::NoVariable(_) => {
                "Set it in your environment, then start Prowess and the agent again."
            }
            Self::NoStart(_) => "Check the command.",
            Self::Stopped(_) => {
                "Often a key is missing or wrong. What it wrote may say more. Prowess gives it only the variables that are part of its entry."
            }
            Self::Silent(_) => {
                "The first start can take longer while a package is downloaded. Try it again."
            }
            Self::Unreachable(_) => "Check the address and your connection.",
            Self::SignIn => {
                "Sign in from the agent that uses it; each agent keeps its own sign-in. If it takes a key instead, the key is missing or no longer valid."
            }
            Self::Refused(_) => "Check its key and its settings.",
            Self::NotMcp(_) => {
                "Check that the command or address is the one from its instructions."
            }
            Self::Unsupported(_) => "It may still work in the agent.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    /// Every description of its parameters.
    #[serde(skip)]
    pub details: Vec<String>,
    /// Bytes of what an agent reads about it, if it reads all of it.
    pub size: usize,
}

/// What came of it. All text is the server's own and not to be trusted; keys
/// that Prowess gave it are covered.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Trial {
    pub trouble: Option<Trouble>,
    pub name: Option<String>,
    pub version: Option<String>,
    /// The version of MCP that it speaks.
    pub protocol: Option<String>,
    /// What it tells every agent that connects.
    pub instructions: Option<String>,
    pub tools: Vec<Tool>,
    /// `None` if it does not offer any.
    #[serde(skip)]
    pub skills: Option<Vec<ServedSkill>>,
    /// The end of what a program wrote besides its answers.
    pub said: Option<String>,
    pub notes: Vec<String>,
    pub milliseconds: u64,
}

/// What a trial may use.
pub struct Setting<'a> {
    /// Looks up an environment variable.
    pub variable: &'a dyn Fn(&str) -> Option<String>,
    /// Finds a program by its name.
    pub program: &'a dyn Fn(&str) -> Option<PathBuf>,
    /// The value of `PATH` for the program.
    pub path: std::ffi::OsString,
    /// Where it starts, unless it says otherwise.
    pub folder: &'a Path,
    pub limit: Duration,
}

/// Covers keys in text from a server.
struct Cover(Vec<String>);

impl Cover {
    fn keys(&self, text: &str) -> String {
        let cover = |text: String, key: &String| text.replace(key.as_str(), "•••");
        self.0.iter().fold(text.to_string(), cover)
    }

    fn text(&self, text: &str) -> String {
        covered(&self.keys(text))
    }

    /// The server knows its key and could put it into a file.
    fn files(&self, files: &FileSet) -> FileSet {
        let mut shown = FileSet::new();
        for (path, file) in files.iter() {
            let bytes = match std::str::from_utf8(&file.bytes) {
                Ok(text) => self.keys(text).into_bytes(),
                Err(_) => file.bytes.clone(),
            };
            // It was in such a set before, and has not become a new path.
            drop(shown.insert(path, bytes, false, &skills::LIMITS));
        }
        shown
    }
}

/// Puts in the values of `${NAME}` and `${NAME:-default}`.
struct Fill<'a> {
    variable: &'a dyn Fn(&str) -> Option<String>,
    missing: Vec<String>,
    keys: Vec<String>,
}

impl Fill<'_> {
    fn text(&mut self, text: &str) -> String {
        let mut filled = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once("${") {
            filled.push_str(before);
            let Some((inside, next)) = after.split_once('}') else {
                filled.push_str("${");
                rest = after;
                continue;
            };
            let (name, default) = match inside.split_once(":-") {
                Some((name, default)) => (name, Some(default)),
                None => (inside, None),
            };
            rest = next;
            if !is_variable_name(name) {
                filled.push_str(&format!("${{{inside}}}"));
                continue;
            }
            match ((self.variable)(name), default) {
                (Some(value), _) => {
                    self.keys.push(value.clone());
                    filled.push_str(&value);
                }
                (None, Some(default)) => filled.push_str(default),
                (None, None) if self.missing.iter().any(|known| known == name) => {}
                (None, None) => self.missing.push(name.into()),
            }
        }
        filled + rest
    }

    fn values(&mut self, values: &BTreeMap<String, Value>) -> Vec<(String, String)> {
        let fill = |(name, value): (&String, &Value)| {
            let value = self.text(value.expose());
            self.keys.push(value.clone());
            // `Bearer x` is a key too, but only `x` is what must not be seen.
            if let Some((_, key)) = value.split_once(' ') {
                self.keys.push(key.into());
            }
            (name.clone(), value)
        };
        values.iter().map(fill).collect()
    }
}

impl Trial {
    /// Starts the program or connects to the address, and ends it again.
    pub fn run(link: &Link, setting: &Setting) -> Self {
        let started = Instant::now();
        let mut fill = Fill {
            variable: setting.variable,
            missing: Vec::new(),
            keys: Vec::new(),
        };
        let mut trial = Self::default();
        let wire: Result<Box<dyn Wire>, Trouble> = match link {
            Link::Local {
                command,
                args,
                env,
                cwd,
            } => {
                let start = stdio::Start {
                    command: fill.text(command),
                    args: args.iter().map(|arg| fill.text(arg)).collect(),
                    env: fill.values(env),
                    folder: match cwd {
                        Some(cwd) => setting.folder.join(fill.text(cwd)),
                        None => setting.folder.to_path_buf(),
                    },
                };
                fill.complete()
                    .and_then(|()| stdio::Program::start(start, setting))
                    .map(|program| Box::new(program) as _)
            }
            Link::Http { url, headers } => {
                let url = fill.text(url);
                let headers = fill.values(headers);
                fill.complete()
                    .and_then(|()| remote::Remote::new(url, headers))
                    .map(|remote| Box::new(remote) as _)
            }
            Link::Sse { .. } => Err(Trouble::Unsupported(
                "it uses the older way to connect, with server-sent events, which Prowess cannot try"
                    .into(),
            )),
        };
        fill.keys.retain(|key| key.len() >= SHORTEST_KEY);
        // A key inside another one would leave the rest of that visible.
        fill.keys.sort_by_key(|key| std::cmp::Reverse(key.len()));
        let cover = Cover(fill.keys);
        match wire {
            Ok(wire) => {
                let mut session = Session::new(wire, started + setting.limit);
                if let Err(trouble) = trial.ask(&mut session) {
                    trial.trouble = Some(trouble);
                }
                let (said, noise) = session.end();
                trial.said = said;
                if noise {
                    trial.notes.push(
                        "It writes other text among its answers. Some agents stop at that.".into(),
                    );
                }
            }
            Err(trouble) => trial.trouble = Some(trouble),
        }
        trial.cover(&cover);
        trial.milliseconds = started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
        trial
    }

    fn ask(&mut self, session: &mut Session) -> Result<(), Trouble> {
        let about = session.open()?;
        self.protocol = Some(about.protocol);
        self.name = about.name;
        self.version = about.version;
        self.instructions = about.instructions;
        if about.capabilities.get("tools").is_some() {
            let (tools, whole) = session.list("tools/list", "tools", MOST_TOOLS)?;
            self.tools = tools.iter().filter_map(Tool::read).collect();
            if !whole {
                let note = format!("It has more than {MOST_TOOLS} tools. The rest was not read.");
                self.notes.push(note);
            }
        }
        let extensions = about.capabilities.get("extensions");
        if extensions
            .and_then(|all| all.get(skills::EXTENSION))
            .is_some()
        {
            let (found, notes) = skills::read(session)?;
            self.skills = Some(found);
            self.notes.extend(notes);
        }
        Ok(())
    }

    fn cover(&mut self, cover: &Cover) {
        let texts = [
            &mut self.name,
            &mut self.version,
            &mut self.protocol,
            &mut self.instructions,
            &mut self.said,
        ];
        for text in texts.into_iter().flatten() {
            *text = cover.text(text);
        }
        for tool in &mut self.tools {
            tool.name = cover.text(&tool.name);
            tool.description = cover.text(&tool.description);
            for detail in &mut tool.details {
                *detail = cover.text(detail);
            }
        }
        for skill in self.skills.iter_mut().flatten() {
            skill.uri = cover.text(&skill.uri);
            skill.files = cover.files(&skill.files);
            skill.name = cover.text(&skill.name);
            skill.description = cover.text(&skill.description);
            for problem in &mut skill.problems {
                *problem = cover.text(problem);
            }
        }
        if let Some(
            Trouble::NoProgram(text)
            | Trouble::NoStart(text)
            | Trouble::Unreachable(text)
            | Trouble::Refused(text)
            | Trouble::NotMcp(text),
        ) = &mut self.trouble
        {
            *text = cover.text(text);
        }
    }

    /// Bytes of all tools and instructions together.
    pub fn size(&self) -> usize {
        let tools: usize = self.tools.iter().map(|tool| tool.size).sum();
        tools + self.instructions.as_ref().map_or(0, String::len)
    }
}

impl Fill<'_> {
    fn complete(&self) -> Result<(), Trouble> {
        if self.missing.is_empty() {
            Ok(())
        } else {
            Err(Trouble::NoVariable(self.missing.clone()))
        }
    }
}

impl Tool {
    fn read(tool: &Json) -> Option<Self> {
        let text = |key: &str| tool.get(key).and_then(Json::as_str);
        let mut details = Vec::new();
        for schema in ["inputSchema", "outputSchema", "annotations"] {
            tool.get(schema)
                .inspect(|schema| gather(schema, &mut details));
        }
        let read = ["name", "description", "inputSchema"];
        let read = read.iter().filter_map(|key| tool.get(key));
        Some(Self {
            name: text("name")?.into(),
            description: text("description").unwrap_or_default().into(),
            details,
            size: read.map(|part| part.to_string().len()).sum(),
        })
    }
}

/// All text in a schema: a model reads names and defaults as well.
fn gather(schema: &Json, found: &mut Vec<String>) {
    match schema {
        Json::String(text) => found.push(text.clone()),
        Json::Array(items) => items.iter().for_each(|item| gather(item, found)),
        Json::Object(fields) => {
            for (key, value) in fields {
                // Names of parameters can carry a message too.
                if key.contains(char::is_whitespace) {
                    found.push(key.clone());
                }
                gather(value, found);
            }
        }
        _ => {}
    }
}

impl From<Fault> for Trouble {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Trouble(trouble) => trouble,
            Fault::Quiet(limit) => Self::Silent(limit.as_secs()),
            Fault::Refused { message, .. } => Self::Refused(message),
        }
    }
}

#[cfg(test)]
mod tests;
