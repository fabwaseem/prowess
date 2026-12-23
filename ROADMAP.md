# Roadmap

Written on 2026-12-23, after 0.7.0. It says what comes next and why. [Every idea](docs/roadmap/ideas.md) has its own list, and the [research](docs/research/FUTURE.md) has the evidence.

## Vision

Manage everything your AI agents use from one place, and always be able to answer: *what is installed, where did it come from, what does it cost, is it dangerous, and which copy will my agent actually use?*

Prowess is local-first and open source. It needs no account, no background service and no telemetry.

## Where we stand

After 0.9.0:

| We are ahead | We are behind |
|---|---|
| Skills, MCP servers and plugins as equals in one app | Nothing on GitHub that comments on a pull request |
| Danger signs before installing, and undo | No list that says where each thing came from |
| Which copy each agent really uses | Our own rules are not measured |
| Lockfile, policies and CI | Not signed, and in no package manager |
| Tests, context cost, sets, instructions and a move to another computer, for 37 agents | No users yet, so nothing here is confirmed by them |

## The order

Each version has one subject and is useful alone. IDs point to the [list](docs/roadmap/ideas.md). Within a version, **bold** decides whether it is done; the rest may move.

### 0.8 See what you have (released in 0.9.0)

*Everything an agent gets, what it costs and whether it works.*

- Done: **Skills that MCP servers bring** (S3). First, because Claude Code turns them on for Team and Enterprise plans on 21 January 2027, and no check at install sees them
- Done: **Try a server:** does it start, what tools does it have, why does it fail (S2). S1 and S3 need this
- Done: **Context cost** for each skill, server and plugin, and what to turn off (S1)
- Done: **A first start** that shows what was found and what to do next (P4)
- Done: **Claude Desktop** (X1)
- Done: **moving from Gemini CLI to Antigravity** (M5), or between any two agents
- Done: **servers that nobody looks after any more** (T7)
- Done: **many at once** (M8)
- Done: **trending** (F2)
- Done: **`.zip` and `.skill` files** (M10), **stopping a download** (P8)
- Done: **a report for bugs** (P11)
- Done: **agents can suggest servers and plugins**, with a skill that teaches them how (G1, G2)
- Done: weekly checks with the real agents (X3)

*Done when:* someone with 5 servers and 20 skills sees within a minute what each agent loads, how large it is, and which server is broken.

### Stop and ask

Before 0.9, talk to at least ten people who use two or more agents, found through the launch, issues and comments. If they need something else more, this order changes. Without that, 0.9 to 0.11 are informed guesses.

This has not happened. The author chose to go on, so 0.9 was built on such guesses, and the conversations are still worth more than another feature.

### 0.9 One setup everywhere (released in 0.9.0)

*The right things for each project, on each computer.*

- Done: **sets** of skills, servers and plugins, turned on as one (M1)
- Done: **instructions,** `AGENTS.md`, `CLAUDE.md` and others, and which one each agent reads (M2)
- Done: **move to a new computer,** without keys in the file (M3)
- Done: plugins in `prowess.toml` (M6)
- Done: own agents and folders (M9), six more agents (X2)
- Done: links that open the app (M7)
- Done: search in everything installed (S5), own tags, notes and favourites (S8)

*Done when:* a new computer has the same setup after one command, and changing from one project's set to another's takes one click.

### 0.10 Trust

*Know more, and be honest about what we do not know.*

- **Measure our rules** and publish the result, also if it is bad (T1). This comes before new rules
- Built, not released: **tools that change** after you agreed to them (T2)
- Built, not released: **known malicious** packages of servers (T4). For skills and plugins we found no list that is both checked and names repositories
- Built, not released: **what they leave behind** (T5) and what agents remember (K5)
- Built, not released: **hooks outside plugins** (K3)
- Built, not released: **keys in the system's safe** (T3)
- Built, not released: **a second opinion** from a model, only when asked for (T6)
- Built, not released: CycloneDX and SPDX (T11), `pre-commit` (T12)

*Done when:* the published figures can be repeated by anyone, and no key has to stand in a file for the agents we tested.

### 0.11 Authors

*Make something good once, for every agent.*

- Built, not released: **make an Agent Plugin** (A1)
- Built, not released: **test a skill** with your own agent (A2), so far only Claude Code
- Built, not released: notes about what is new (A5), overlapping skills (S4), a quality score (F1)
- Built, not released: writing in the app (A3), publishing (A4)
- Built, not released: recommendations (F3), shared sets (F4), importers for `apm.yml` and `skills-lock.json` (M11)

*Done when:* a skill goes from an empty folder to a tested plugin that two different agents load.

### 1.0 Ready for everyone

*Nothing new, everything solid.*

- **Signed** for Windows and macOS (P1), and in WinGet and the main lists of Homebrew and Scoop, where they accept us (P2)
- Built, not released: Homebrew and Scoop install from this repository (P2)
- **Checked by hand** on macOS and Linux (P7), with screen readers (P6). Every page is checked for them in the tests, but nobody has used one with it yet
- Built, not released: **a stable `prowess.toml`**, with the promise that the lockfile and `--json` have had since 0.1: a version of its own, and no silent breaks
- Built, not released: Windows on ARM and `.rpm` (P3), a documentation website (P10)
- Intel Macs (P3), other languages (P5)

*Done when:* someone who has never heard of Prowess installs it without a warning from the system.

### After 1.0 Teams

A catalogue of approved things (O1), our policies as settings that agents enforce themselves (O2), updates as pull requests (O5), reports over many repositories (O3), and other CI systems than GitHub (O7). Signatures and a private registry only after talking to five organisations.

### Always

- New versions of MCP: 30 March 2027, then every six months (G3)
- Agents that change their folders or formats (X3, X4)
- Security reports before everything else

## Dates we do not control

| Date | What | For us |
|---|---|---|
| 12 January 2027 | Product Hunt launch | The first users. What they say goes into *Stop and ask* |
| 21 January 2027 | Claude Code turns on skills from MCP servers for Team and Enterprise | S3 should be out |
| 30 March 2027 | Next MCP version | G3 |

We give no dates for our own versions.

## How we decide

1. Does it help to answer one of the questions in the vision?
2. Did people ask for it, or does something break without it?
3. Does it work for several agents?
4. Can it stay local, reversible and explained?
5. Does another tool already do it well? Then we link to it.

What we [will not build](docs/roadmap/ideas.md#what-we-will-not-build): model providers and keys, usage costs, chat history, a registry of our own, a format of our own, telemetry, or a label that says "safe".

## How we know it works

There is no telemetry, so we look at what is public: downloads of each version (automatic ones are in there too), issues opened by others, pull requests, and what people say when asked. Stars are nice and prove little.

## Biggest risks

| Risk | Likelihood | Impact | Response |
|---|---|---|---|
| Nobody finds it | High | High | Launch, package managers, signing. Talk to users before 0.9 |
| CC Switch or Skills Manager adds the rest | High | High | Be the one that explains and checks. That is harder to add than a list |
| Agents build it in themselves | High | Medium | They do it for themselves only. Stay the place for all of them |
| Too much for few people | High | High | One subject for each version; "may move" is meant |
| Agents change folders or formats | High | Medium | Agents are rows in a table with their evidence; weekly checks |
| People read a clean check as "safe" | High | High | Never say it; publish what we miss |
| Trying a server runs its code | Certain | High | Only on request, after showing what will start |
| The AGPL keeps companies away | Medium | Medium | Ask in the first conversations with teams |
| The name is hard to search for, and trademarks are unchecked | High | Medium | Say what it manages wherever it stands (D-014) |

## What came before

Phases 0 to 7 led to 0.7.0. Their pages stay as a record; what was left of them is in the list of ideas.

| Phase | Status |
|---|---|
| [0 Research](docs/roadmap/phase-0.md), [1 Engine and command line](docs/roadmap/phase-1.md) | Done |
| [2 Agents](docs/roadmap/phase-2.md) | Done, except agents that need an account to test (X4) |
| [3 Package management](docs/roadmap/phase-3.md) | Mostly done; left: importers, notes about what is new (M11, A5) |
| [4 Security and quality](docs/roadmap/phase-4.md) | Policies, SARIF, recommendations and the GitHub Action done; left: measuring, score, tests (T1, F1, A2) |
| [5 Discovery](docs/roadmap/phase-5.md) | Discovery done; a registry of our own is dropped |
| [6 Desktop app](docs/roadmap/phase-6.md) | Released; left: signing, checks by hand, screen readers (P1, P6, P7) |
| [7 Organisations](docs/roadmap/phase-7.md) | The MCP server is done; the rest is *After 1.0* |

## Promises that stay

- An error or crash at any step leaves either the old or the new state after the next command.
- No command removes a file that Prowess did not install, or that you edited, unless you say so. A backup is kept even then.
- A failed check of something online never looks like success.
- Nothing is installed without a person who saw the plan.
- The command line, engine, agents and app stay open source. No feature moves from free to paid. Possible paid services later: hosted private registries, organisation policy and audit history, and support.

Requirements have their own pages: [security](SECURITY.md), [performance](PERFORMANCE.md), [compatibility](COMPATIBILITY.md) and [testing](TESTING.md). What is built is in [features](FEATURES.md).

Versions follow [Semantic Versioning](https://semver.org). Documentation changes together with the behaviour.
