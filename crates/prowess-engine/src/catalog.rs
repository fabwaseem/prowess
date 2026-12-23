// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Full-text search over sources the user added. Everything here can be
//! rebuilt, so the database is never a source of truth.

use crate::error::{EngineError, IoContext};
use prowess_source::Candidate;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MIGRATIONS: &[&str] = &["
CREATE TABLE sources (
  id           INTEGER PRIMARY KEY,
  spec         TEXT NOT NULL UNIQUE,
  revision     TEXT NOT NULL,
  refreshed_at INTEGER NOT NULL
);
CREATE TABLE skills (
  id          INTEGER PRIMARY KEY,
  source_id   INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  description TEXT NOT NULL,
  path        TEXT NOT NULL,
  UNIQUE (source_id, path)
);
CREATE VIRTUAL TABLE skills_fts USING fts5(
  name, description, content='skills', content_rowid='id', tokenize='porter unicode61'
);
CREATE TRIGGER skills_added AFTER INSERT ON skills BEGIN
  INSERT INTO skills_fts(rowid, name, description) VALUES (new.id, new.name, new.description);
END;
CREATE TRIGGER skills_deleted AFTER DELETE ON skills BEGIN
  INSERT INTO skills_fts(skills_fts, rowid, name, description)
  VALUES ('delete', old.id, old.name, old.description);
END;
"];

#[derive(Debug)]
pub struct Catalog {
    db: Connection,
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hit {
    pub name: String,
    pub description: String,
    pub source: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceRow {
    pub source: String,
    pub revision: String,
    pub refreshed_at: u64,
    pub skills: u64,
}

impl Catalog {
    pub fn open(path: &Path) -> Result<Self, EngineError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).at("create", parent)?;
        }
        let fail = |source| EngineError::Catalog {
            path: path.to_path_buf(),
            source,
        };
        let mut db = Connection::open(path).map_err(fail)?;
        db.busy_timeout(Duration::from_secs(5)).map_err(fail)?;
        db.pragma_update(None, "foreign_keys", true).map_err(fail)?;
        let version: usize = db
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .map_err(fail)? as usize;
        if version > MIGRATIONS.len() {
            return Err(EngineError::CatalogTooNew(path.to_path_buf()));
        }
        if version < MIGRATIONS.len() {
            db.pragma_update(None, "journal_mode", "wal")
                .map_err(fail)?;
            migrate(&mut db).map_err(fail)?;
        }
        Ok(Self {
            db,
            path: path.to_path_buf(),
        })
    }

    fn wrap<T>(&self, result: rusqlite::Result<T>) -> Result<T, EngineError> {
        result.map_err(|source| EngineError::Catalog {
            path: self.path.clone(),
            source,
        })
    }

    /// Adds a source, or replaces everything known about it.
    pub fn put(
        &mut self,
        spec: &str,
        revision: &str,
        skills: &[&Candidate],
    ) -> Result<usize, EngineError> {
        let result = put(&mut self.db, spec, revision, skills);
        self.wrap(result)
    }

    pub fn revision(&self, spec: &str) -> Result<Option<String>, EngineError> {
        self.wrap(
            self.db
                .query_row(
                    "SELECT revision FROM sources WHERE spec = ?1",
                    [spec],
                    |row| row.get(0),
                )
                .optional(),
        )
    }

    pub fn remove(&self, spec: &str) -> Result<(), EngineError> {
        match self.wrap(
            self.db
                .execute("DELETE FROM sources WHERE spec = ?1", [spec]),
        )? {
            0 => Err(EngineError::NoSuchSource(spec.into())),
            _ => Ok(()),
        }
    }

    pub fn sources(&self) -> Result<Vec<SourceRow>, EngineError> {
        let query = || {
            self.db
                .prepare(
                    "SELECT spec, revision, refreshed_at,
                            (SELECT count(*) FROM skills WHERE source_id = sources.id)
                     FROM sources ORDER BY spec",
                )?
                .query_map([], |row| {
                    Ok(SourceRow {
                        source: row.get(0)?,
                        revision: row.get(1)?,
                        refreshed_at: row.get::<_, i64>(2)?.max(0) as u64,
                        skills: row.get::<_, i64>(3)?.max(0) as u64,
                    })
                })?
                .collect()
        };
        self.wrap(query())
    }

    /// Skills matching every word, then, if there are none, any word.
    pub fn search(&self, text: &str, limit: usize) -> Result<Vec<Hit>, EngineError> {
        // Each word is quoted, so FTS5 operators in it have no effect.
        let words: Vec<String> = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(|word| format!("\"{word}\"*"))
            .collect();
        for joiner in [" AND ", " OR "] {
            let hits = self.wrap(self.matching(&words.join(joiner), limit))?;
            if !hits.is_empty() || words.len() < 2 {
                return Ok(hits);
            }
        }
        Ok(Vec::new())
    }

    /// The skills with exactly this name in one source.
    pub fn named(&self, source: &str, name: &str) -> Result<Vec<Hit>, EngineError> {
        let query = || {
            self.db
                .prepare(
                    "SELECT s.name, s.description, o.spec, s.path
                     FROM skills s JOIN sources o ON o.id = s.source_id
                     WHERE o.spec = ?1 AND s.name = ?2 ORDER BY s.path",
                )?
                .query_map([source, name], hit)?
                .collect()
        };
        self.wrap(query())
    }

    fn matching(&self, query: &str, limit: usize) -> rusqlite::Result<Vec<Hit>> {
        if query.is_empty() {
            return Ok(Vec::new());
        }
        self.db
            .prepare_cached(
                "SELECT s.name, s.description, o.spec, s.path
                 FROM skills_fts f JOIN skills s ON s.id = f.rowid JOIN sources o ON o.id = s.source_id
                 WHERE skills_fts MATCH ?1
                 ORDER BY bm25(skills_fts, 8.0, 1.0), s.name, o.spec
                 LIMIT ?2",
            )?
            .query_map(params![query, limit as i64], hit)?
            .collect()
    }
}

fn hit(row: &rusqlite::Row<'_>) -> rusqlite::Result<Hit> {
    Ok(Hit {
        name: row.get(0)?,
        description: row.get(1)?,
        source: row.get(2)?,
        path: row.get(3)?,
    })
}

fn migrate(db: &mut Connection) -> rusqlite::Result<()> {
    // Taking the write lock first means two processes cannot both migrate.
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let version = tx.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))? as usize;
    for sql in MIGRATIONS.iter().skip(version) {
        tx.execute_batch(sql)?;
    }
    tx.pragma_update(None, "user_version", MIGRATIONS.len() as i64)?;
    tx.commit()
}

fn put(
    db: &mut Connection,
    spec: &str,
    revision: &str,
    skills: &[&Candidate],
) -> rusqlite::Result<usize> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let tx = db.transaction()?;
    tx.execute("DELETE FROM sources WHERE spec = ?1", [spec])?;
    tx.execute(
        "INSERT INTO sources (spec, revision, refreshed_at) VALUES (?1, ?2, ?3)",
        params![spec, revision, now as i64],
    )?;
    let id = tx.last_insert_rowid();
    let mut count = 0;
    {
        let mut insert = tx.prepare(
            "INSERT INTO skills (source_id, name, description, path) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for skill in skills {
            if let (Some(name), Some(description)) = (skill.name(), skill.description()) {
                insert.execute(params![id, name, description, skill.path])?;
                count += 1;
            }
        }
    }
    tx.commit()?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(name: &str, description: &str) -> Candidate {
        Candidate {
            path: format!("skills/{name}"),
            parsed: Ok((name.into(), description.into())),
            hidden: false,
            also_at: Vec::new(),
        }
    }

    #[test]
    fn search_ranks_names_and_survives_odd_input() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/catalog.db");
        let mut catalog = Catalog::open(&path).unwrap();
        let (a, b, c) = (
            candidate("forms", "Works with react and testing"),
            candidate("react", "Components"),
            candidate("pdf", "Extracting text"),
        );
        assert_eq!(catalog.put("github:o/r", "1", &[&a, &b, &c]).unwrap(), 3);
        let names = |text: &str| -> Vec<String> {
            catalog
                .search(text, 10)
                .unwrap()
                .into_iter()
                .map(|hit| hit.name)
                .collect()
        };
        assert_eq!(names("react"), ["react", "forms"]);
        assert_eq!(names("reac test"), ["forms"]);
        assert_eq!(names("extract"), ["pdf"]);
        assert_eq!(
            catalog.named("github:o/r", "pdf").unwrap()[0].path,
            "skills/pdf"
        );
        assert!(catalog.named("github:o/r", "pd").unwrap().is_empty());
        assert_eq!(names("pdf react").len(), 3, "falls back to any word");
        for odd in ["", "\"", "NOT", "a OR", "* -", "name:x", "🦀"] {
            names(odd);
        }
        drop(catalog);

        let mut catalog = Catalog::open(&path).unwrap();
        catalog.put("github:o/r", "2", &[&c]).unwrap();
        assert!(
            catalog.search("react", 10).unwrap().is_empty(),
            "old rows leave the index"
        );
        assert_eq!(catalog.sources().unwrap()[0].skills, 1);
        catalog.remove("github:o/r").unwrap();
        assert!(catalog.search("pdf", 10).unwrap().is_empty());
        assert!(catalog.remove("github:o/r").is_err());
    }

    #[test]
    fn refuses_newer_and_corrupt_databases() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalog.db");
        let catalog = Catalog::open(&path).unwrap();
        catalog.db.pragma_update(None, "user_version", 99).unwrap();
        drop(catalog);
        assert!(matches!(
            Catalog::open(&path),
            Err(EngineError::CatalogTooNew(_))
        ));
        let bad = dir.path().join("bad.db");
        std::fs::write(&bad, "not a database, but long enough to be read as one").unwrap();
        assert!(matches!(
            Catalog::open(&bad),
            Err(EngineError::Catalog { .. })
        ));
    }
}
