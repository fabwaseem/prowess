//! Search and the catalogue behind it, plus cleaning up downloads.

use super::App;
use crate::args::SourceCommand;
use crate::failure::{Failure, Outcome, exit};
use crate::ui::{BOLD, DIM, clean, count, paint};
use prowess_engine::{Catalog, EngineError};
use prowess_source::{Origin, SourceSpec};
use serde_json::json;

impl App<'_> {
    fn catalog(&self) -> Result<Catalog, Failure> {
        Ok(Catalog::open(&self.engine.catalog_path())?)
    }

    pub fn search(&self, words: &[String], limit: usize) -> Result<Outcome, Failure> {
        let catalog = self.catalog()?;
        let hits = catalog.search(&words.join(" "), limit)?;
        if hits.is_empty() {
            let hint = if catalog.sources()?.is_empty() {
                "No sources yet. Add one: `prowess source add owner/repo`."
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
                    self.ui
                        .say("No sources yet. Add one: `prowess source add owner/repo`.");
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

/// Only whole remote repositories make sense in the catalogue.
fn catalog_id(source: &str) -> Result<String, Failure> {
    let spec = SourceSpec::parse(source)?;
    if spec.skill.is_some() || !spec.requested.to_string().is_empty() {
        return Err(Failure::usage(
            "add a whole repository, without a skill or version",
        ));
    }
    match spec.origin {
        Origin::Local(_) => Err(Failure::usage("only git repositories can be added")),
        origin => Ok(origin.id()),
    }
}
