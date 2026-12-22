# Phase 2: Agent integrations

**Complexity:** L · **Depends on:** Phase 1

## Objective

Turn *Documented* into *Tested* and make switching from other tools painless.

## Features

- Every agent in the matrix tested or honestly downgraded
- `agents configure`: default agents per project and user
- `adopt` for skills installed by `gh`. For `npx skills` it is done
- Optional links instead of copies (`--link`)
- Enable and disable a skill without removing it
- Monorepo support: skills in subdirectories, reported per agent
- More agents, chosen by request

## Technical tasks

- Verification harness that installs an agent in a container or VM and asks it what it loaded
- Recognise older versions of a skill in `adopt`, by searching the source's history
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
