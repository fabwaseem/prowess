# Phase 1: Core engine and CLI

**Complexity:** L · **Depends on:** Phase 0

## Objective

A local package manager that is safer than copying folders, and useful with no network service.

## Features

- **Install** from GitHub, GitLab, any git URL or a local folder, one skill or many
- **Remove, update, outdated, list, info, status**
- **Lockfile** with commit and checksum; `install --frozen` reproduces it
- **Transactions** with crash recovery, history and `rollback`
- **Audit** of prose and scripts, and **validate** against the specification
- **Doctor** including which copy each agent loads
- **Search** over sources you add, offline after refresh
- Two agents tested for real: Claude Code and OpenCode

## Technical tasks

- `core`: frontmatter, validation, safe paths, `FileSet`, checksum with public test vectors
- `source`: spec parser; bare fetch; `ls-tree` and `cat-file --batch`; discovery that merges byte-identical duplicates
- `agents`: table, detection by executable and configuration, smallest covering set
- `audit`: rule table, Unicode scan, evidence masking
- `engine`: scope, lock, plan, journal, apply, recover, history, doctor, SQLite catalogue
- `cli`: commands, prompts, JSON, exit codes, completions
- CI on three systems, licence and advisory checks

## Acceptance criteria

- Failure at every transaction step recovers to the old or new state
- Editing an installed skill and updating never loses the edit
- `--frozen` on a second machine gives the same checksums
- A remote that cannot be reached never gives exit 0
- Both tested agents list an installed skill
- No test reads or writes the real home directory

## Testing

- All layers in [TESTING.md](../../TESTING.md)
- Fixtures: valid, invalid, malicious, huge, case-colliding, symlinked
- Benchmarks recorded with hardware

## Risks

- Windows refuses to rename a folder an agent has open → retry, then roll back cleanly
- Directory swaps are not atomic together → journal and recovery

## Done when

Acceptance criteria pass on Windows, Linux and macOS in CI, and no critical bug is open.

## Status on 2026-12-22

| Criterion | State |
|---|---|
| Recovery after failure at every step | Met, tested with errors, crashes, and crashes during recovery |
| Edits are never lost | Met |
| Same checksums on a second machine | Met in a test that deletes all local state; not tried on two computers |
| Unreachable remote never exits 0 | Met |
| Both agents list an installed skill | Met on Windows |
| Tests never touch the real home folder | Met |
| Passing on Windows, Linux and macOS in CI | **Open.** Passes on Windows, and on Linux in a container. The workflows have never run, and macOS is untested |

Before the first release: put the licence notices of the bundled dependencies into the archives, and check trademarks for the name.
