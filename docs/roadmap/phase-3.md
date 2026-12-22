# Phase 3: Advanced package management

**Complexity:** L · **Depends on:** Phase 1

**Done:** manifest, required skills, `tree`, `why`, previews with `--dry-run`. How it works: [project file](../PROJECT-FILE.md). The lockfile stays at version 1, because no release before 0.1.0 could misread the new fields.

**Left:** optional requirements, changelogs, an importer for `apm.yml`, and asking the specification community about the `metadata` key.

## Objective

Declare what a project needs and resolve it the same way everywhere.

## Features

- `prowess.toml` manifest with version ranges
- Dependencies between skills, required and optional
- Deterministic resolver with readable conflict explanations
- `tree`, `why`, and update previews for the whole graph
- Changelogs and breaking-change notes when upstream provides them
- Importers for `apm.yml` and `skills-lock.json`

## Technical tasks

- Decide where a skill declares dependencies: a sidecar file, or `metadata` keys agreed with the specification community
- PubGrub, compared with a simpler exact approach
- Lockfile version 2 with automatic, reversible upgrade
- A dependency must name its source; a parent can never redirect another package's source

## Acceptance criteria

- Same inputs give the same lockfile on every OS
- Cycles and conflicts name the full path that caused them
- Lockfile version 1 still works

## Testing

- Property tests: the result satisfies every constraint
- Recorded resolution cases, including impossible ones

## Risks

- Few skills declare dependencies today → check demand first
- Splitting the ecosystem with a new format → propose upstream before shipping

## Done when

A project with transitive dependencies restores identically in CI on three systems.
