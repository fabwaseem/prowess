# Phase 2: Agent integrations

**Complexity:** L · **Depends on:** Phase 1

**Left:** Windsurf, Roo Code and Cursor need an account to test. The scheduled rerun of the agent checks is not set up. Links instead of copies were dropped, see [D-017](../../DECISIONS.md).

## Objective

Turn *Documented* into *Tested* and make switching from other tools painless.

## Features

- Windsurf, Roo Code and Cursor tested or honestly downgraded. Six agents are done
- Default agents per user and per project
- `adopt` for skills installed by `npx skills` and `gh skill`
- Several projects in one repository
- More agents, chosen by request

## Technical tasks

- Verification harness that installs an agent in a container or VM and asks it what it loaded
- Per-agent precedence inside one scope

## Acceptance criteria

- Matrix shows version, OS and date for each *Tested* agent
- `adopt` changes nothing but the notes that `gh` adds to `SKILL.md`, and can be undone

## Testing

- Fixture per agent for detect, install, update, remove, rollback and conflict
- Scheduled job reruns verification and opens an issue on change

## Risks

- Graphical agents have no way to list skills → documented manual check
- Agents need accounts → skip and mark *Documented*

## Done when

Eight agents tested, and a user of `npx skills` can move over with one command.
