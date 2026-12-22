# Changelog

Format: [Keep a Changelog](https://keepachangelog.com). Versioning: [SemVer](https://semver.org).

## [Unreleased]

### Added
- `mcp`, with which an agent can search your sources and suggest skills, and `suggestions` to answer it.
- `create` and `pack`, for people who write skills.
- Packages of the desktop app for Windows, macOS and Linux. It updates itself, when you agree.
- `source add` takes websites, so `search` and `recommend` cover them.
- An early desktop app: see, compare, install, share between agents, and undo.

### Fixed
- Several downloads from one repository at the same moment could fail on Windows.

## [0.1.0] - 2026-12-23

The first release.

### Added
- Websites as sources, such as `web:vercel.com`.
- `prowess.toml`, `init` and `install --prune`.
- Skills that require other skills, with `tree` and `why`.
- `--recursive` for repositories with several projects, and default agents per project.
- Policies for organisations and projects, and `policy` to check them.
- `audit --sarif`, and a rule for skills that both read secrets and send data.
- `recommend`, which searches your sources for what a project uses.
- `adopt`, which takes over skills installed by `npx skills` or `gh skill`, also older versions with `--deep`.
- `disable` and `enable`.
- `agents --set-default` to choose which agents to install for.
- Codex, Copilot, Gemini and Cline checked against the real programs.
- Downloads limited to the skills that are needed, in one request per source.
- Command line with `install`, `remove`, `update`, `outdated`, `list`, `info`, `inspect`, `status`, `audit`, `validate`, `rollback`, `history`, `doctor`, `agents`, `search`, `source`, `clean` and `completions`.
- Lockfile with commit and checksum, for projects and for the user account.
- Changes that either happen completely or not at all, with crash recovery and rollback.
- Security audit of instructions and code.
- Nine agents; Claude Code 2.1.337 and OpenCode 2.3.2 checked against the real program on Windows 11.
- Research, architecture and roadmap.
