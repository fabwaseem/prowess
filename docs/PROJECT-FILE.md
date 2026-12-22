# The project file, required skills and policies

## `prowess.toml`

What a project wants, written by people. `prowess.lock` records exactly what that led to. Commit both.

```toml
agents = ["claude-code", "codex"]   # optional: who gets the skills, for everyone on the project

[skills]
pdf = "anthropics/skills"           # newest version of the default branch
review = "owner/repository@^1.2"    # newest version tag in this range
tables = "https://git.example.com/team/skills.git#v2.0.0"
wrangler = "web:developers.cloudflare.com"   # a website that publishes skills
ours = "./skills/ours"              # a folder in this project
```

`prowess init` writes one from what is installed. It is optional: without it, the lockfile is enough.

| Command | With a `prowess.toml` |
|---|---|
| `install` | Installs what is listed and missing, or listed with another source or version |
| `install --prune` | Also removes what is not listed |
| `install --frozen` | Uses the lockfile only, and fails with `out-of-date` if the two disagree |
| `install <source>`, `remove`, `adopt`, `rollback` | Change the file to match. Your comments and order stay |
| `agents --project --set-default claude,codex` | Sets `agents`. Applies to skills installed from then on |

A repository can hold several projects, each in a folder with its own `prowess.toml`. `install`, `status` and `policy` take `--recursive` to go through all of them. Hidden folders and `node_modules`, `target`, `vendor`, `dist` and `build` are left out.

## Skills that need other skills

An author lists them in `SKILL.md`, separated by spaces or commas:

```yaml
---
name: release-notes
description: Writes release notes. Use when preparing a release.
metadata:
  prowess-requires: changelog owner/repository/git-history@^1.2
---
```

| Form | Meaning |
|---|---|
| `changelog` | A skill in the same source, at the same version |
| `owner/repository/skill@^1.2` | A skill from GitHub or, with `gitlab:`, GitLab |
| `skill=https://git.example.com/x.git#^1.2` | A skill from any other git address |

`metadata` is part of the Agent Skills format, so other tools ignore the line.

- Required skills are installed for the same agents, shown in the plan like all others, and removed when nothing needs them any more.
- A folder can hold only one version. The newest one that suits everybody is taken. If there is none, nothing changes and the message names who wants what.
- Prowess does not go back to an older version of a skill to find one with easier requirements. Ask for that version yourself.
- A downloaded skill cannot require a folder on your computer, and cannot change where another skill comes from.
- `prowess tree` shows the whole picture, `prowess why <skill>` explains one.

## Policies

A policy says what may be installed.

```toml
allow = ["my-org/*", "anthropics/skills", "git:https://git.my-org.com/*"]
block = ["my-org/experiments"]
pin = true                  # only version tags and commits
fail-on = "high"            # audit findings from this severity on
agents = ["claude-code"]    # only these may get skills
mode = "enforce"            # or "warn"

[[exceptions]]
skill = "deploy"
rule = "pipe-to-shell"      # an audit rule, or: source, pin, agent
reason = "Official installer, read on 2026-12-01"
expires = "2027-06-30"
```

- **Organisation:** `~/.prowess/policy.toml`, or the file that `PROWESS_POLICY` names. If the variable is set and the file is missing, nothing can be installed.
- **Project:** the same settings under `[policy]` in `prowess.toml`.

A skill has to pass both. Nothing in a project can loosen the organisation's policy, and neither `--force` nor `--allow-critical` skips either one.

A website has no versions to pin, so `pin = true` rules all of them out.

Every install, update and rollback is checked, and `prowess policy` checks what is there already. It exits 4 when something is not allowed, so it works in CI.

`*` stands for any text and case does not matter. `block` recognises the usual ways to write a GitHub or GitLab address, but a copy under another name gets past it. Use `allow` where it matters.

A policy is a rule for people who want to follow it. Someone who controls the computer can remove the file or use another tool.
