# Features

`[x]` built, with an automated test · `[~]` partly built, the text says what is missing · `[ ]` not built.

## Installing (Phase 1)

- [x] Sources: GitHub, GitLab, any git URL over HTTPS or SSH, local folders. HTTPS was also tried by hand against GitHub; SSH and GitLab only have their parsing tested
- [x] One skill, several, or every skill in a source
- [x] Follow a branch, a tag, a commit or a version range such as `^1.2`
- [x] Smallest set of folders that covers the chosen agents
- [x] Show the plan first; `--dry-run`; approval required
- [x] Refuse to replace edited skills, unmanaged folders and links
- [x] Adopt a folder whose content is already identical
- [~] Interactive choice when a source has several skills: built and tried by hand in a Linux terminal, no automated test
- [ ] Links instead of copies (Phase 2)
- [x] `adopt` skills that `npx skills` installed, without changing them, also older versions
- [x] Download only the skills that are needed
- [ ] Adopt skills installed by `gh skill` (Phase 2)

## Keeping (Phase 1)

- [x] `list`, `info`, `remove`, including skills from other tools in the lists
- [x] `outdated` and `update`, with changed files and *new* findings shown
- [x] `disable` and `enable` a skill without forgetting it
- [x] Notice moved tags, skills gone from their source, and unreachable sources
- [x] Lockfile with commit and checksum; `install --frozen` for CI
- [x] `status`: compare every installed file with the lockfile
- [x] `history` and `rollback`, which can itself be rolled back
- [x] Recovery from an error or crash at any step
- [x] Several processes at once
- [ ] Manifest file and dependencies between skills (Phase 3)

## Checking (Phase 1)

- [x] `validate` against the Agent Skills specification
- [x] `audit` of prose and code for installed skills, sources and folders
- [x] Critical findings block installation
- [x] `doctor`: which copy of a skill each agent uses, broken links, damaged installs
- [x] `inspect` a source without installing
- [ ] Policy file, scoring, compatibility analysis, recommendations (Phase 4)

## Finding (Phase 1)

- [x] `search` over sources you add, without a network
- [ ] Registries, categories, trending (Phase 5)

## Agents

- [x] Nine agents in the table, detected by program or settings folder
- [x] Claude Code, OpenCode, Codex, Copilot, Gemini and Cline checked against the real programs
- [x] Default agents: `agents --set-default`
- [ ] Windsurf, Roo Code and Cursor checked the same way (Phase 2)

See [COMPATIBILITY.md](COMPATIBILITY.md).

## Command line (Phase 1)

- [x] `--json` for every command except `completions`, stable exit codes
- [x] `--quiet`, `--verbose`; no colour when piped or with `NO_COLOR`
- [x] Text from skills cannot send control codes to the terminal
- [x] Completions for PowerShell, Bash, Zsh and Fish
- [~] Progress: one line per step, no percentages
- [ ] Enable and disable without removing (Phase 2)

## Later

- [ ] Desktop application (Phase 6)
- [ ] MCP server, signatures, organisations (Phase 7)
- [ ] Creating and publishing skills: `create`, `publish` (Phase 5)
