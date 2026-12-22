# Changelog

Format: [Keep a Changelog](https://keepachangelog.com). Versioning: [SemVer](https://semver.org).

## [Unreleased]

### Added
- `adopt`, which takes over skills installed by `npx skills`, also older versions with `--deep`.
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
