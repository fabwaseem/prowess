# Roadmap

## Vision

Manage every AI agent skill, plugin and MCP server from one place, and always be able to answer three questions: *what is installed, where did it come from, and which copy will my agent actually use?*

Prowess is local-first and open source. It needs no account, no daemon and no telemetry.

## Who it is for

| Audience | Their problem | What they get |
|---|---|---|
| Developer using two or more agents | The same skills and servers set up again and again, drifting | One command, fewest copies, one inventory of skills, servers and plugins |
| Team lead | Everyone has a different setup | A lockfile that reproduces it, checked in CI |
| Skill author | No way to know if a skill is valid or alarming | `validate` and `audit` locally and in CI |
| Security reviewer | Skills, servers and plugins that nobody reviewed | Evidence with file and line, and policy (Phase 4) |

## Core journeys

1. **First install.** `prowess install anthropics/skills/pdf` → sees the plan and findings → approves → the agent has it.
2. **New laptop.** Clone the project → `prowess install --frozen` → identical content or a clear failure.
3. **Update without fear.** `prowess update --dry-run` shows changed files and new findings → update → `prowess rollback` if it was worse.
4. **"Why is my agent ignoring my skill?"** `prowess doctor` → "Claude Code loads the user copy, which hides the project copy".
5. **CI.** `prowess status` and `prowess audit` fail the build on drift or risk.

## Phases

| Phase | Outcome | Complexity | Depends on | Status |
|---|---|---|---|---|
| [0 Research and architecture](docs/roadmap/phase-0.md) | Decisions grounded in evidence | M | — | Done |
| [1 Core engine and CLI](docs/roadmap/phase-1.md) | A safe, useful local package manager | L | 0 | Done |
| [2 Agent integrations](docs/roadmap/phase-2.md) | Every listed agent tested | L | 1 | Done except for three agents that need an account to test |
| [3 Advanced package management](docs/roadmap/phase-3.md) | Manifest and dependency resolution | L | 1 | Mostly done |
| [4 Security and quality](docs/roadmap/phase-4.md) | Policy, scoring, recommendations | L | 1 | In progress: policy, SARIF and recommendations done |
| [5 Registry and discovery](docs/roadmap/phase-5.md) | Search beyond your own sources | XL | 3, 4 | Started: websites work as sources, `pack` makes one, and skills, MCP servers and plugins can be discovered |
| [6 Desktop application](docs/roadmap/phase-6.md) | The same engine with a UI | XL | 1–4 stable | Released with 0.2.0; by-hand checks on macOS and Linux are left |
| [7 Enterprise and ecosystem](docs/roadmap/phase-7.md) | Signing, federation, MCP server | XL | 5 | Started: an MCP server for agents, and managing their MCP servers and plugins |

Phases 2, 3 and 4 can run in parallel once Phase 1 is released.

## MVP scope

**In:** git and local sources, validation, agent detection, two tested adapters, install, remove, list, update, lockfile, audit, rollback, doctor, search over sources you add.

**Out, on purpose:** dependency resolution, a manifest file, scoring, recommendations, HTTP registries, desktop, MCP server, running skill scripts.

## Requirements

- **Functional:** [FEATURES.md](FEATURES.md)
- **Security:** [SECURITY.md](SECURITY.md)
- **Performance:** [PERFORMANCE.md](PERFORMANCE.md)
- **Compatibility:** [COMPATIBILITY.md](COMPATIBILITY.md)
- **Testing:** [TESTING.md](TESTING.md)

Reliability targets for Phase 1:
- An error or crash at any step leaves either the old or the new state after the next command. Tested by injecting failures at each step.
- No command removes a file Prowess did not install, or that the user edited, unless `--force` is given. A backup is kept even then.
- A failed remote check never exits 0.

## Biggest risks

| Risk | Likelihood | Impact | Response |
|---|---|---|---|
| APM already covers most needs | High | High | Compete on precedence, safety and audit depth; test that with users before Phase 5 |
| An ordinary word as a name is hard to find in a search, and trademarks are unchecked | High | Medium | Say what it manages wherever the name stands; check trademarks before release ([D-014](DECISIONS.md)) |
| Agents change directories without notice | High | Medium | Adapters are data, carry an evidence level, and are retested against real agents |
| Users read a clean audit as "safe" | High | High | The tool never says "safe"; every report states its limits |
| Lookalike and dependency-confusion attacks | Medium | High | No default registry; names resolve only to an explicit source |
| Scope: eight phases, few contributors | High | High | Each phase ships on its own; stop after any |

## Releases

Semantic versioning. `0.x` until Phase 4 is done. The lockfile and `--json` output each have their own version and are covered by the compatibility promise from `0.1`.

Channels: signed GitHub release archives with checksums and an SBOM first; then `cargo install`, WinGet, Homebrew and Scoop.

## Documentation

README for the first five minutes, `--help` as the reference, and this set of files for contributors. A documentation site comes with Phase 5. Docs change in the same pull request as the behaviour.

## Community

Public roadmap, decision log, issue templates, and adapter contributions as the easy entry point: an adapter is one table entry plus evidence.

## Sustainability

The CLI, engine, adapters and registry protocol stay open source. Possible paid services later: hosted private registries, organisation policy and audit history, and support. No feature moves from free to paid.
