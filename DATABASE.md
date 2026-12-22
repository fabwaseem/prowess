# Data storage

## Principle

The **lockfile is the source of truth** for what is installed. SQLite holds only data that can be rebuilt. Deleting `catalog.db` loses nothing but the list of sources you added for search.

This is narrower than the original brief, which listed installations and history as tables. Keeping them in two places would mean two answers after a crash. See [D-006](DECISIONS.md).

| Data | Where | Why |
|---|---|---|
| Installed skills | `prowess.lock` | Reviewed and merged in git |
| History and backups | `state/<scope>/history/<tx>/` | Must be next to the files it restores |
| Sources, skill index | `catalog.db` | Needs full-text search |

## Schema, version 1

```sql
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
CREATE VIRTUAL TABLE skills_fts USING fts5(name, description, content='skills', content_rowid='id', tokenize='porter unicode61');
-- plus triggers that keep skills_fts in step with skills
```

## Rules

- `PRAGMA user_version` holds the schema version. Migrations run in one transaction each.
- A database from a newer Prowess is refused with a message, never modified.
- `foreign_keys = ON`, WAL journal, 5 second busy timeout.
- A corrupt catalogue produces an error that names the file and says it is safe to delete.
- No secrets, no file contents.

## Phase 5

The registry server uses PostgreSQL with its own schema: publishers, packages, versions, artifacts, advisories and audit log. It shares no tables with the local catalogue.
