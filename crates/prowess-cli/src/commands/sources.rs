// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Search and the catalogue behind it, plus cleaning up downloads.

use super::App;
use crate::args::SourceCommand;
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, clean, count, paint};
use prowess_engine::{Catalog, EngineError};
use prowess_engine::{find_project_root, technologies};
use prowess_source::{Origin, SourceSpec};
use serde_json::json;

const NO_SOURCES: &str =
    "No sources yet. Add one: `prowess source add owner/repo` or `web:example.com`.";

impl App<'_> {
    pub fn catalog(&self) -> Result<Catalog, Failure> {
        Ok(Catalog::open(&self.engine.catalog_path())?)
    }

    pub fn recommend(&self, limit: usize) -> Result<Outcome, Failure> {
        let root = find_project_root(&self.cwd, &self.engine.environment().home);
        let catalog = self.catalog()?;
        let context = self
            .engine
            .project(&root)
            .unwrap_or_else(|_| self.engine.user());
        self.ui.progress("Getting the lists…");
        let known = self.engine.recommend(&context, limit)?;
        for reason in &known.missing {
            self.ui.warn(clean(reason));
        }
        let mut results = Vec::new();
        for technology in technologies(&root)? {
            let hits = catalog.search(technology.word, limit)?;
            let listed = known.found.iter().find(|one| one.technology == technology);
            if hits.is_empty() && listed.is_none() {
                continue;
            }
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, technology.word),
                paint(DIM, format!("because of {}", technology.evidence))
            ));
            let row = |kind: &str, name: &str, from: String, about: &str| {
                self.ui.data(format!(
                    "  {kind} {} {}",
                    clean(name),
                    paint(DIM, clean(&from))
                ));
                self.ui.table(&[vec![format!("    {}", clean(about))]]);
            };
            let plain = |source: &str| {
                let short = source.strip_prefix("github:");
                short.unwrap_or(source).to_string()
            };
            for hit in &hits {
                row("skill", &hit.name, plain(&hit.source), &hit.description);
            }
            for one in listed.iter().flat_map(|one| &one.skills) {
                let from = format!("{}, {} installs", plain(&one.source), one.installs);
                row("skill", &one.name, from, &one.description);
            }
            for one in listed.iter().flat_map(|one| &one.servers) {
                let from = format!("{} stars", one.stars.unwrap_or_default());
                row("server", &one.name, from, &one.description);
            }
            for one in listed.iter().flat_map(|one| &one.plugins) {
                let from = format!("for {}", one.agent);
                row("plugin", &one.id(), from, &one.offer.description);
            }
            results.push(json!({
                "technology": technology,
                "skills": hits,
                "listed": listed,
            }));
        }
        if results.is_empty() {
            self.ui.say(
                "Nothing in this project's files names a technology I know, or nothing fits it.",
            );
        } else {
            self.ui.say("Chosen by name and by how many use it, not by quality. `prowess inspect` and `prowess server show` tell more, and a plugin is looked into before it is installed.");
        }
        Outcome::ok(json!({ "results": results, "missing": known.missing }))
    }

    pub fn search(&self, words: &[String], limit: usize) -> Result<Outcome, Failure> {
        let catalog = self.catalog()?;
        let hits = catalog.search(&words.join(" "), limit)?;
        if hits.is_empty() {
            let hint = if catalog.sources()?.is_empty() {
                NO_SOURCES
            } else {
                "Nothing found."
            };
            self.ui.say(hint);
        }
        for hit in &hits {
            let source = hit.source.strip_prefix("github:").unwrap_or(&hit.source);
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, clean(&hit.name)),
                paint(DIM, clean(source))
            ));
            self.ui
                .table(&[vec![format!("  {}", clean(&hit.description))]]);
        }
        Outcome::ok(json!({ "results": hits }))
    }

    pub fn popular(&self, words: &[String], limit: usize) -> Result<Outcome, Failure> {
        self.ui.progress("Getting the list…");
        let mut list = self.engine.popular()?;
        let words: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
        list.skills.retain(|skill| {
            let text = format!("{} {} {}", skill.name, skill.source, skill.description);
            let text = text.to_lowercase();
            words.iter().all(|word| text.contains(word))
        });
        list.skills.truncate(limit);
        if list.skills.is_empty() {
            self.ui.say("Nothing found.");
        }
        for skill in &list.skills {
            let source = skill.source.strip_prefix("github:");
            self.ui.data(format!(
                "{} {}",
                paint(BOLD, clean(&skill.name)),
                paint(
                    DIM,
                    format!(
                        "{}  {} installs",
                        clean(source.unwrap_or(&skill.source)),
                        skill.installs
                    )
                )
            ));
            self.ui
                .table(&[vec![format!("  {}", clean(&skill.description))]]);
        }
        Outcome::ok(json!({ "made": list.made, "results": list.skills }))
    }

    pub fn source(&self, command: SourceCommand) -> Result<Outcome, Failure> {
        match command {
            SourceCommand::Add { source } => {
                let id = catalog_id(&source)?;
                let skills = self.refresh_one(&mut self.catalog()?, &id)?;
                self.ui.say(format!(
                    "Added {} with {}.",
                    clean(&id),
                    count(skills, "skill")
                ));
                Outcome::ok(json!({ "source": id, "skills": skills }))
            }
            SourceCommand::Remove { source } => {
                let id = catalog_id(&source)?;
                self.catalog()?.remove(&id)?;
                self.ui.say(format!("Removed {}.", clean(&id)));
                Outcome::ok(json!({ "source": id }))
            }
            SourceCommand::List => {
                let sources = self.catalog()?.sources()?;
                if sources.is_empty() {
                    self.ui.say(NO_SOURCES);
                }
                let rows: Vec<_> = sources
                    .iter()
                    .map(|s| vec![clean(&s.source), count(s.skills as usize, "skill")])
                    .collect();
                self.ui.table(&rows);
                Outcome::ok(json!({ "sources": sources }))
            }
            SourceCommand::Refresh => {
                let mut catalog = self.catalog()?;
                let mut failed = Vec::new();
                let sources = catalog.sources()?;
                for row in &sources {
                    if let Err(failure) = self.refresh_one(&mut catalog, &row.source) {
                        self.ui.warn(format!(
                            "{}: {}",
                            clean(&row.source),
                            clean(&failure.message)
                        ));
                        failed.push(json!({ "source": row.source, "error": failure.message }));
                    }
                }
                self.ui.say(format!(
                    "Refreshed {}.",
                    count(sources.len() - failed.len(), "source")
                ));
                let exit = if failed.is_empty() { 0 } else { exit::FAILED };
                Outcome::with(
                    json!({ "sources": catalog.sources()?, "failed": failed }),
                    exit,
                )
            }
        }
    }

    fn refresh_one(&self, catalog: &mut Catalog, id: &str) -> Result<usize, Failure> {
        self.ui.progress(format!("Fetching {}…", clean(id)));
        let spec = SourceSpec::parse(id.strip_prefix("git:").unwrap_or(id))?;
        let fetched = self.engine.fetch(&spec, &self.cwd)?;
        let offered = fetched.offered();
        if offered.is_empty() {
            return Err(EngineError::NoSkills(id.into()).into());
        }
        Ok(catalog.put(id, fetched.revision().unwrap_or_default(), &offered)?)
    }

    pub fn clean(&self, backups: bool, yes: bool) -> Result<Outcome, Failure> {
        let what = if backups {
            "Delete downloaded repositories, and all backups but the latest?"
        } else {
            "Delete downloaded repositories? They are fetched again when needed."
        };
        self.ui.confirm(what, yes)?;
        self.engine.clear_cache()?;
        let mut deleted = 0;
        if backups {
            for context in self.scopes(false)? {
                deleted += self.engine.prune_history(&context, 1)?;
            }
        }
        self.ui.say("Done.");
        Outcome::ok(json!({ "cache": true, "backups": deleted }))
    }
}

/// Only whole repositories and websites make sense in the catalogue.
fn catalog_id(source: &str) -> Result<String, Failure> {
    let spec = SourceSpec::parse(source)?;
    if spec.skill.is_some() || !spec.requested.to_string().is_empty() {
        return Err(Failure::usage(
            "add a whole repository or website, without a skill or version",
        ));
    }
    match spec.origin {
        Origin::Local(_) => Err(Failure::usage("a folder cannot be added")),
        origin => Ok(origin.id()),
    }
}
