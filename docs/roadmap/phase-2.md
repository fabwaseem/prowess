# Phase 2: Agent integrations

**Complexity:** L · **Depends on:** Phase 1

## Objective

Turn *Documented* into *Tested* and make switching from other tools painless.

## Features

- Every agent in the matrix tested or honestly downgraded
- `agents configure`: default agents per project and user
- `adopt`: take over skills installed by hand, by `skills` or by `gh`, matching them to their source by checksum
- Optional links instead of copies (`--link`)
- Download only the skills that are needed instead of the whole commit
- Enable and disable a skill without removing it
- Monorepo support: skills in subdirectories, reported per agent
- More agents, chosen by request

## Technical tasks

- Verification harness that installs an agent in a container or VM and asks it what it loaded
- Reader for `skills-lock.json` and `~/.agents/.skill-lock.json`
- Junctions on Windows, symlinks elsewhere, with loop checks
- Per-agent precedence inside one scope

## Acceptance criteria

- Matrix shows version, OS and date for each *Tested* agent
- `adopt` changes no file content and can be undone
- Links never lead outside the scope

## Testing

- Fixture per agent for detect, install, update, remove, rollback and conflict
- Scheduled job reruns verification and opens an issue on change

## Risks

- Graphical agents have no way to list skills → documented manual check
- Agents need accounts → skip and mark *Documented*

## Done when

Eight agents tested, and a user of `npx skills` can move over with one command.
