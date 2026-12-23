// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Looking for something new, whatever it is.

use super::App;
use crate::args::KindArg;
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, YELLOW, clean, count, paint, shorten};
use serde_json::{Map, json};

const WIDTH: usize = 100;

/// One result, whatever it is.
pub struct Line {
    pub name: String,
    pub note: String,
    pub description: String,
}

impl App<'_> {
    pub fn discover(
        &self,
        words: &[String],
        only: &[KindArg],
        limit: usize,
    ) -> Result<Outcome, Failure> {
        let words: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
        let wants = |kind| only.is_empty() || only.contains(&kind);
        let mut data = Map::new();
        // One list that cannot be had must not hide the others.
        let mut failures = Vec::new();
        for (kind, name, command) in [
            (KindArg::Skills, "skills", "prowess install <source>/<name>"),
            (KindArg::Servers, "servers", "prowess server add <name>"),
            (KindArg::Plugins, "plugins", "prowess plugin install <name>"),
        ] {
            if !wants(kind) {
                continue;
            }
            let found = match kind {
                KindArg::Skills => self.discover_skills(&words, limit),
                KindArg::Servers => self.discover_servers(&words, limit),
                KindArg::Plugins => self.discover_plugins(&words, limit),
            };
            let (lines, total, results) = match found {
                Ok(found) => found,
                Err(failure) => {
                    self.ui.warn(clean(&failure.message));
                    failures.push(failure);
                    continue;
                }
            };
            let title = match kind {
                KindArg::Skills => count(total, "skill"),
                KindArg::Servers => count(total, "MCP server"),
                KindArg::Plugins => count(total, "plugin"),
            };
            self.ui.say(format!(
                "{}{}",
                paint(BOLD, title),
                paint(DIM, format!("   {command}"))
            ));
            for line in lines {
                self.ui.data(format!(
                    "  {} {}",
                    paint(BOLD, clean(&line.name)),
                    paint(DIM, clean(&line.note))
                ));
                let description = clean(&line.description);
                if !description.is_empty() {
                    self.ui
                        .data(format!("    {}", shorten(&description, WIDTH)));
                }
            }
            data.insert(name.into(), json!({ "total": total, "results": results }));
        }
        if data.is_empty() && !failures.is_empty() {
            return Err(failures.swap_remove(0));
        }
        self.ui.say(paint(
            YELLOW,
            "Popular does not mean safe. Prowess shows what is in it before it installs anything.",
        ));
        let failed: Vec<_> = failures.iter().map(|failure| &failure.message).collect();
        data.insert("failed".into(), json!(failed));
        Ok(Outcome {
            data: data.into(),
            exit: if failures.is_empty() { 0 } else { exit::FAILED },
        })
    }

    fn discover_skills(&self, words: &[String], limit: usize) -> Found {
        self.ui.progress("Getting the list of skills…");
        let mut skills = self.engine.popular()?.skills;
        skills.retain(|skill| {
            let text = format!("{} {} {}", skill.name, skill.source, skill.description);
            has_all(&text.to_lowercase(), words)
        });
        // The most installed stay first among those with the words in their name.
        skills.sort_by_key(|skill| !has_all(&skill.name.to_lowercase(), words));
        let total = skills.len();
        skills.truncate(limit);
        let line = |skill: &prowess_engine::PopularSkill| {
            let source = skill.source.strip_prefix("github:");
            let source = source.unwrap_or(&skill.source);
            Line {
                name: skill.name.clone(),
                note: format!("{source}  {}", count_of(skill.installs, "install")),
                description: skill.description.clone(),
            }
        };
        Ok((skills.iter().map(line).collect(), total, json!(skills)))
    }

    fn discover_servers(&self, words: &[String], limit: usize) -> Found {
        self.ui.progress("Getting the list of MCP servers…");
        let mut servers = self.engine.listed_servers()?.servers;
        servers.retain(|server| has_all(&server.text(), words));
        servers.sort_by_key(|server| !has_all(&server.name.to_lowercase(), words));
        let total = servers.len();
        servers.truncate(limit);
        let line = |server: &prowess_engine::ListedServer| {
            let stars = server.stars.map(|stars| count_of(stars, "star"));
            let key = server.key.then(|| "needs a key".to_string());
            let by_hand = server.runs.is_empty().then(|| "by hand only".to_string());
            let notes: Vec<_> = [stars, key, by_hand].into_iter().flatten().collect();
            Line {
                name: server.name.clone(),
                note: notes.join(", "),
                description: server.description.clone(),
            }
        };
        Ok((servers.iter().map(line).collect(), total, json!(servers)))
    }
}

/// What to show, how many there are, and the same for programs.
pub type Found = Result<(Vec<Line>, usize, serde_json::Value), Failure>;

pub fn has_all(text: &str, words: &[String]) -> bool {
    words.iter().all(|word| text.contains(word))
}

pub fn count_of(many: u64, what: &str) -> String {
    count(usize::try_from(many).unwrap_or(usize::MAX), what)
}
