// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Changing plugins, with the agents' own commands. They alone know everything
//! that has to change together, and they get the last word.

use crate::agents::switched_codex;
use crate::{PluginError, Reach};
use prowess_agents::{Environment, find, find_program};
use prowess_source::{Ran, run};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Downloads a whole marketplace on a slow connection.
const LONG: Duration = Duration::from_secs(900);
const SHORT: Duration = Duration::from_secs(90);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase", tag = "do")]
pub enum Order {
    /// `market` is the repository or folder to add before, if the agent does
    /// not know it yet. For Gemini, Qwen and Grok, `id` is an
    /// address.
    Install {
        id: String,
        market: Option<String>,
        revision: Option<String>,
    },
    Enable {
        id: String,
    },
    Disable {
        id: String,
    },
    Remove {
        id: String,
    },
    Update {
        id: String,
    },
}

/// What will happen, before it does.
#[derive(Debug, Clone)]
pub struct Orders {
    agent: &'static str,
    /// Where to run it: what counts for a project counts in its folder.
    folder: PathBuf,
    steps: Vec<Step>,
}

#[derive(Debug, Clone)]
enum Step {
    Run(Vec<String>),
    /// Codex has no command for turning a plugin on or off.
    Switch {
        id: String,
        on: bool,
    },
}

/// An agent's program, also one that is not on the search path.
pub fn program(env: &Environment, agent: &str) -> Option<PathBuf> {
    let known = find(agent)?.executables;
    let on_path = known.iter().find_map(|name| find_program(env, name));
    on_path.or_else(|| {
        // The one inside the Codex app.
        let builds = env.home.join("AppData/Local/OpenAI/Codex/bin");
        let builds = (agent == "codex").then(|| std::fs::read_dir(builds).ok())??;
        let programs = builds.flatten().map(|build| build.path().join("codex.exe"));
        programs.filter(|path| path.is_file()).max_by_key(|path| {
            std::fs::metadata(path)
                .and_then(|meta| meta.modified())
                .ok()
        })
    })
}

/// Names come from lists that others wrote, and become words of a command.
fn is_plain(word: &str) -> bool {
    let usual = |c: char| c.is_alphanumeric() || "@/._-~:+#\\ ".contains(c);
    !word.is_empty() && !word.starts_with('-') && word.chars().all(usual)
}

/// Whether the agent can have a plugin in one project only.
pub fn for_projects(agent: &str) -> bool {
    !matches!(agent, "codex" | "github-copilot" | "grok")
}

impl Orders {
    pub fn new(
        agent: &'static str,
        order: &Order,
        reach: Reach,
        folder: &Path,
    ) -> Result<Self, PluginError> {
        let cannot = |why: &str| Err(PluginError::Cannot(why.into()));
        let words = match order {
            Order::Install {
                id,
                market,
                revision,
            } => [Some(id), market.as_ref(), revision.as_ref()],
            Order::Enable { id }
            | Order::Disable { id }
            | Order::Remove { id }
            | Order::Update { id } => [Some(id), None, None],
        };
        if !words.into_iter().flatten().all(|word| is_plain(word)) {
            return cannot("its name has characters that no plugin should have");
        }
        if agent == "droid" && reach == Reach::Local {
            return cannot("Droid has plugins for the user or for everybody in the project");
        }
        if reach != Reach::User && !for_projects(agent) {
            return cannot("this agent has plugins only for the user, not for one project");
        }
        let run = |words: &[&str]| Step::Run(words.iter().map(ToString::to_string).collect());
        let scope = reach.word();
        let steps = match (agent, order) {
            ("claude-code", Order::Install { id, market, .. }) => {
                let add = |from: &String| {
                    let add = [
                        "plugin",
                        "marketplace",
                        "add",
                        from,
                        "--scope",
                        scope,
                        "--json",
                    ];
                    run(&add)
                };
                let install = run(&["plugin", "install", id, "--scope", scope, "--json"]);
                market.iter().map(add).chain([install]).collect()
            }
            ("claude-code", Order::Enable { id }) => {
                vec![run(&["plugin", "enable", id, "--scope", scope, "--json"])]
            }
            ("claude-code", Order::Disable { id }) => {
                vec![run(&["plugin", "disable", id, "--scope", scope, "--json"])]
            }
            ("claude-code", Order::Remove { id }) => {
                vec![run(&[
                    "plugin",
                    "uninstall",
                    id,
                    "--scope",
                    scope,
                    "--json",
                ])]
            }
            ("claude-code", Order::Update { id }) => {
                vec![run(&["plugin", "update", id, "--scope", scope, "--json"])]
            }
            ("codex", Order::Install { id, market, .. }) => {
                let add = |from: &String| run(&["plugin", "marketplace", "add", from, "--json"]);
                let install = run(&["plugin", "add", id, "--json"]);
                market.iter().map(add).chain([install]).collect()
            }
            ("codex", Order::Enable { id }) => vec![Step::Switch {
                id: id.clone(),
                on: true,
            }],
            ("codex", Order::Disable { id }) => vec![Step::Switch {
                id: id.clone(),
                on: false,
            }],
            ("codex", Order::Remove { id }) => vec![run(&["plugin", "remove", id, "--json"])],
            ("codex", Order::Update { id }) => {
                let Some((_, market)) = id.rsplit_once('@') else {
                    return cannot("it came from no marketplace");
                };
                vec![
                    run(&["plugin", "marketplace", "upgrade", market, "--json"]),
                    run(&["plugin", "add", id, "--json"]),
                ]
            }
            ("github-copilot", Order::Install { id, market, .. }) => {
                let add = |from: &String| run(&["plugin", "marketplace", "add", from]);
                let install = run(&["plugin", "install", id]);
                market.iter().map(add).chain([install]).collect()
            }
            ("github-copilot", Order::Enable { id }) => vec![run(&["plugin", "enable", id])],
            ("github-copilot", Order::Disable { id }) => vec![run(&["plugin", "disable", id])],
            ("github-copilot", Order::Remove { id }) => vec![run(&["plugin", "uninstall", id])],
            ("github-copilot", Order::Update { id }) => vec![run(&["plugin", "update", id])],
            ("gemini-cli", Order::Install { id, revision, .. }) => {
                if reach != Reach::User {
                    return cannot("Gemini installs extensions for all projects");
                }
                // The user has been asked by Prowess, which shows more.
                let mut words = vec!["extensions", "install", id, "--consent", "--skip-settings"];
                if let Some(revision) = revision {
                    words.extend(["--ref", revision]);
                }
                vec![run(&words)]
            }
            ("gemini-cli", Order::Enable { id }) => {
                let scope = gemini_scope(reach);
                vec![run(&["extensions", "enable", id, "--scope", scope])]
            }
            ("gemini-cli", Order::Disable { id }) => {
                let scope = gemini_scope(reach);
                vec![run(&["extensions", "disable", id, "--scope", scope])]
            }
            ("gemini-cli", Order::Remove { id }) => vec![run(&["extensions", "uninstall", id])],
            ("gemini-cli", Order::Update { id }) => vec![run(&["extensions", "update", id])],
            ("qwen-code", Order::Install { id, revision, .. }) => {
                let mut words = vec!["extensions", "install", id, "--consent"];
                words.extend(["--scope", gemini_scope(reach)]);
                if let Some(revision) = revision {
                    words.extend(["--ref", revision]);
                }
                vec![run(&words)]
            }
            ("qwen-code", Order::Enable { id }) => {
                let scope = gemini_scope(reach);
                vec![run(&["extensions", "enable", id, "--scope", scope])]
            }
            ("qwen-code", Order::Disable { id }) => {
                let scope = gemini_scope(reach);
                vec![run(&["extensions", "disable", id, "--scope", scope])]
            }
            ("qwen-code", Order::Remove { id }) => vec![run(&["extensions", "uninstall", id])],
            ("qwen-code", Order::Update { id }) => vec![run(&["extensions", "update", id])],
            ("droid" | "qoder", Order::Install { id, market, .. }) => {
                let add = |from: &String| run(&["plugin", "marketplace", "add", from]);
                let install = run(&["plugin", "install", id, "--scope", scope]);
                market.iter().map(add).chain([install]).collect()
            }
            ("droid" | "qoder", Order::Remove { id }) => {
                vec![run(&["plugin", "uninstall", id, "--scope", scope])]
            }
            ("droid" | "qoder", Order::Update { id }) => {
                vec![run(&["plugin", "update", id, "--scope", scope])]
            }
            ("qoder", Order::Enable { id }) => {
                vec![run(&["plugin", "enable", id, "--scope", scope])]
            }
            ("qoder", Order::Disable { id }) => {
                vec![run(&["plugin", "disable", id, "--scope", scope])]
            }
            // The user has been asked by Prowess, which shows more.
            ("grok", Order::Install { id, .. }) => {
                vec![run(&["plugin", "install", id, "--trust"])]
            }
            ("grok", Order::Enable { id }) => vec![run(&["plugin", "enable", id])],
            ("grok", Order::Disable { id }) => vec![run(&["plugin", "disable", id])],
            ("grok", Order::Remove { id }) => vec![run(&["plugin", "uninstall", id])],
            ("grok", Order::Update { id }) => vec![run(&["plugin", "update", id])],
            _ => return cannot("Prowess cannot change the plugins of this agent"),
        };
        Ok(Self {
            agent,
            folder: folder.into(),
            steps,
        })
    }

    /// Whether the agent itself has to be on this computer.
    pub fn need_program(&self) -> bool {
        self.steps.iter().any(|step| matches!(step, Step::Run(_)))
    }

    /// Each step in words, for people to read before they agree.
    pub fn shown(&self) -> Vec<String> {
        let name = find(self.agent).map_or(self.agent, |agent| {
            agent.executables.first().unwrap_or(&agent.name)
        });
        let step = |step: &Step| match step {
            Step::Run(words) => format!("{name} {}", words.join(" ")),
            Step::Switch { id, on } => format!("set `enabled = {on}` for {id} in config.toml"),
        };
        self.steps.iter().map(step).collect()
    }

    /// Does it. `write` replaces the content of a file.
    ///
    /// That the agent says it went well is no proof, so look again afterwards.
    pub fn carry_out(
        &self,
        env: &Environment,
        write: &dyn Fn(&Path, &str) -> Result<(), String>,
    ) -> Result<(), PluginError> {
        for step in &self.steps {
            match step {
                Step::Switch { id, on } => {
                    let (path, text) = switched_codex(env, id, *on).map_err(|(_, error)| error)?;
                    write(&path, &text).map_err(PluginError::Io)?;
                }
                Step::Run(words) => self.start(env, words)?,
            }
        }
        Ok(())
    }

    fn start(&self, env: &Environment, words: &[String]) -> Result<(), PluginError> {
        let cannot = |why: String| PluginError::Cannot(why);
        let name = find(self.agent).map_or(self.agent, |agent| agent.name);
        let program = program(env, self.agent)
            .ok_or_else(|| cannot(format!("the {name} program was not found on this computer")))?;
        let mut command = Command::new(program);
        command
            .args(words)
            .current_dir(&self.folder)
            .env("NO_COLOR", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            // Claude Code tries SSH first otherwise, for which many have no key,
            // and gives up after two minutes.
            .env("CLAUDE_CODE_PLUGIN_PREFER_HTTPS", "1")
            .env(
                "CLAUDE_CODE_PLUGIN_GIT_TIMEOUT_MS",
                LONG.as_millis().to_string(),
            )
            .env(
                if cfg!(windows) { "USERPROFILE" } else { "HOME" },
                &env.home,
            )
            .envs(env.moved.iter());
        if let Some(folder) = &env.claude_config_dir {
            command.env("CLAUDE_CONFIG_DIR", folder);
        }
        let quick = ["enable", "disable"]
            .iter()
            .any(|word| words.iter().any(|w| w == word));
        let ran = run(&mut command, None, if quick { SHORT } else { LONG })
            .map_err(|error| cannot(format!("{name}: {error}")))?;
        match outcome(&ran) {
            Ok(()) => Ok(()),
            Err(why) => Err(cannot(format!("{name}: {why}"))),
        }
    }
}

fn gemini_scope(reach: Reach) -> &'static str {
    match reach {
        Reach::User => "user",
        Reach::Project | Reach::Local => "workspace",
    }
}

fn outcome(ran: &Ran) -> Result<(), String> {
    let said = String::from_utf8_lossy(&ran.stdout);
    if ran.status.success() {
        // Grok says so, and calls it a success.
        let pinned = said.lines().find(|line| line.contains(": pinned to "));
        return match pinned {
            Some(_) => Err("it stays at the version that was installed. Remove it and install it again for the newest".into()),
            None => Ok(()),
        };
    }
    let answer = said
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str::<Value>(line.trim()).ok());
    if let Some(answer) = answer {
        let word = |key: &str| answer.get(key).and_then(Value::as_str);
        // What was wanted is so already.
        if matches!(
            word("failureCode"),
            Some("already_in_goal_state" | "not_installed")
        ) {
            return Ok(());
        }
        if let Some(message) = word("message") {
            return Err(message.into());
        }
    }
    let errors = String::from_utf8_lossy(&ran.stderr);
    let last = |text: &str| {
        let mut lines = text.lines().rev().map(plain);
        lines.find(|line| !line.is_empty())
    };
    let why = last(&errors).or_else(|| last(&said));
    Err(why.unwrap_or_else(|| format!("it gave no reason ({})", ran.status)))
}

/// A line without colours, and not endless.
fn plain(line: &str) -> String {
    let mut text = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else if !c.is_control() {
            text.push(c);
        }
    }
    text.trim().chars().take(400).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(agent: &'static str, order: &Order, reach: Reach) -> Result<Vec<String>, String> {
        Orders::new(agent, order, reach, Path::new("."))
            .map(|orders| orders.shown())
            .map_err(|error| error.to_string())
    }

    #[test]
    fn an_install_adds_the_marketplace_first() {
        let order = Order::Install {
            id: "a@m".into(),
            market: Some("o/r".into()),
            revision: None,
        };
        assert_eq!(
            shown("claude-code", &order, Reach::Local).unwrap(),
            [
                "claude plugin marketplace add o/r --scope local --json",
                "claude plugin install a@m --scope local --json"
            ]
        );
        assert_eq!(
            shown("droid", &order, Reach::Project).unwrap(),
            [
                "droid plugin marketplace add o/r",
                "droid plugin install a@m --scope project"
            ]
        );
        for agent in ["codex", "grok"] {
            assert!(shown(agent, &order, Reach::Project).is_err());
        }
        assert!(shown("opencode", &order, Reach::User).is_err());
    }

    #[test]
    fn a_name_cannot_become_an_option_or_another_command() {
        for id in ["--config=x", "a&calc", "a\"b", "a\nb", "a%PATH%", ""] {
            let order = Order::Enable { id: id.into() };
            assert!(shown("claude-code", &order, Reach::User).is_err(), "{id}");
        }
    }

    #[test]
    fn colours_are_left_out_of_what_an_agent_says() {
        assert_eq!(
            plain("\u{1b}[31mIt does not exist.\u{1b}[0m"),
            "It does not exist."
        );
    }
}
