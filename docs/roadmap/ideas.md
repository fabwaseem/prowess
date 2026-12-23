# Every feature we could add

The complete list, so that nothing is forgotten. What comes first is in the [roadmap](../../ROADMAP.md), and the evidence in the [research](../research/FUTURE.md).

**Value** and **effort**: 1 low, 2 medium, 3 high. Both are judgements, not measurements. **When** is a version, *Later* (wanted, no version yet), *Ask* (only if users want it), or *No*.

## See and understand

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| S1 | **Context cost:** how much each skill, server and plugin adds to what an agent reads at the start, for each agent, with what to turn off | 3 | 2 | 0.8 |
| S2 | **Try a server:** start it on request, show whether it works, its tools, and why it fails (missing program, key, sign-in) | 3 | 2 | 0.8 |
| S3 | **Skills from MCP servers:** list them, check them, notice changes, and say how to block them | 3 | 2 | 0.8 |
| S4 | Skills with overlapping descriptions that compete for the same request | 2 | 2 | 0.11 |
| S5 | One search over everything installed, also inside the files | 2 | 1 | 0.9 |
| S6 | What your account has online (claude.ai skills, connectors) beside what is on the computer, as far as the agent shows it | 2 | 3 | Later |
| S7 | Which skills are really used, from the agent's own local records, only if turned on | 2 | 3 | Ask |
| S8 | Own tags, notes and favourites | 1 | 1 | 0.9 |
| S9 | A map of what depends on what: plugins, servers, skills | 1 | 2 | Later |

## Set up and move

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| M1 | **Sets:** a named group of skills, servers and plugins, for example "Frontend" or "Writing", turned on and off as one, for each project | 3 | 3 | 0.9 |
| M2 | **Instructions:** see, edit, compare and share `AGENTS.md`, `CLAUDE.md` and the like, and which of them each agent reads | 3 | 3 | 0.9 |
| M3 | **Move to a new computer:** save everything of an account to a file or a private git repository and restore it, without keys | 3 | 2 | 0.9 |
| M4 | Keep several computers the same by themselves, over that repository | 2 | 3 | Later |
| M5 | **From one agent to another:** copy skills, servers and instructions, first from Gemini CLI to Antigravity | 2 | 2 | 0.8 |
| M6 | Plugins in `prowess.toml` and in the lockfile | 2 | 2 | 0.9 |
| M7 | Links that open the app with an install: `prowess://`. They only show the plan, never install | 2 | 1 | 0.9 |
| M8 | Do things to many at once: update, turn off, remove, give to an agent | 2 | 1 | 0.8 |
| M9 | Own agents and folders, for programs we do not know | 2 | 2 | 0.9 |
| M10 | Install from a `.zip` or `.skill` file | 1 | 1 | 0.8 |
| M11 | Import `apm.yml`, `skills-lock.json` and `.mcp.json` | 2 | 2 | 0.11 |
| M12 | WSL: manage the agents inside it from Windows | 2 | 3 | Later |
| M13 | Other computers over SSH, and dev containers | 2 | 3 | Ask |
| M14 | Turn off a single skill inside a plugin, where the agent has a setting for it | 2 | 2 | Later |
| M15 | A tray icon to change sets quickly | 1 | 2 | Later |
| M16 | Move your changes to a skill along when it is updated, as a merge | 2 | 3 | Later |
| M17 | Copy a skill to your own repository to change it, and still see what its author changes | 2 | 2 | Later |

## More than skills, servers and plugins

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| K1 | Subagents: see, install and share them. The formats differ between agents | 2 | 3 | Later |
| K2 | Commands and prompts: see and share them. Many agents turn these into skills | 1 | 2 | Later |
| K3 | **Hooks outside plugins: see and check them**, because they run by themselves | 3 | 2 | 0.10 |
| K4 | Permissions: what each agent may do without asking, and what is too open | 3 | 3 | Later |
| K5 | Memory files: see what an agent has remembered | 2 | 2 | 0.10 |
| K6 | Themes, status lines, output styles | 1 | 2 | Ask |

## Safety

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| T1 | **Measure our rules** on public labelled samples, and publish what they catch and miss | 3 | 2 | 0.10 |
| T2 | **Tools that change:** remember what a server's tools said when you agreed, and show what is different | 3 | 2 | 0.10 |
| T3 | **Keys in the system's safe** (Windows Credential Manager, Keychain, Secret Service), given to a server only when it starts | 3 | 3 | 0.10 |
| T4 | **A list of known malicious** skills, servers and plugins, checked on your computer, with a warning if you have one | 3 | 2 | 0.10 |
| T5 | **What is left behind:** after removing something suspicious, look at memory, hooks, start-up entries and settings | 3 | 2 | 0.10 |
| T6 | A second opinion from a model: your own agent or a local model, off by default, shown as an opinion | 2 | 3 | 0.10 |
| T7 | Servers that are archived, abandoned or renamed | 2 | 1 | 0.8 |
| T8 | Known weaknesses in the packages of servers, from OSV | 2 | 2 | Later |
| T9 | Proof of origin: npm and GitHub attestations, shown and usable in a policy | 2 | 3 | Later |
| T10 | Start servers in a container with few rights. ToolHive does this well; first look at working with it | 2 | 3 | Ask |
| T11 | List of everything installed as CycloneDX or SPDX | 2 | 1 | 0.10 |
| T12 | A check before each commit (`pre-commit`) | 1 | 1 | 0.10 |

## Find and choose

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| F1 | A quality score from things anyone can check, always beside the risk, never as a promise | 2 | 2 | 0.11 |
| F2 | Trending and new, from the daily lists we already make | 2 | 1 | 0.8 |
| F3 | Recommendations for a project across skills, servers and plugins, each with its reason | 2 | 2 | 0.11 |
| F4 | Collections: sets that others share as a file or link | 2 | 2 | 0.11 |
| F5 | A page on the website for each skill, server and plugin, with its check | 2 | 3 | Later |
| F6 | Reviews and comments | 1 | 3 | No |
| F7 | Sources with a login: private GitLab, Azure DevOps, Artifactory | 2 | 2 | Later |

## For authors

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| A1 | **Make an Agent Plugin** from skills and servers, with the versions that Claude Code and others need | 3 | 2 | 0.11 |
| A2 | **Test a skill:** does it start when it should, and not when it should not, with your own agent and your own prompts | 3 | 3 | 0.11 |
| A3 | Write a skill in the app: editor, preview, live check, and size in the context | 2 | 2 | 0.11 |
| A4 | Publish: tag, notes and a check in one command | 2 | 2 | 0.11 |
| A5 | Notes about what is new, shown when updating | 2 | 1 | 0.11 |
| A6 | A badge for a README that says when and with what it was checked, never "safe" | 1 | 1 | Ask |

## For teams

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| O1 | **Team catalogue:** a git repository with approved skills, servers and plugins, shown first in Discover | 3 | 2 | After 1.0 |
| O2 | Write our policy as the settings that agents enforce themselves, such as Claude Code's managed settings | 3 | 2 | After 1.0 |
| O3 | A report over many repositories: who uses what, and what breaks a rule | 2 | 2 | After 1.0 |
| O4 | Requests: "I would like this server", and someone approves | 2 | 3 | Ask |
| O5 | Updates as pull requests, with the changes and new danger signs | 3 | 2 | After 1.0 |
| O6 | Signatures and a private registry | 2 | 3 | Ask |
| O7 | GitLab CI, Azure Pipelines and others, beside GitHub | 1 | 1 | After 1.0 |

## With agents

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| G1 | A skill that teaches agents to use Prowess instead of writing into folders | 2 | 1 | 0.8 |
| G2 | Agents can suggest servers and plugins too, not only skills | 2 | 1 | 0.8 |
| G3 | Follow the MCP versions of March and September 2027 | 3 | 2 | Always |
| G4 | One MCP server in front of all others, that loads tools when needed. Several exist, and agents begin to do it themselves | 1 | 3 | No |
| G5 | Extensions for VS Code and JetBrains | 2 | 3 | Ask |

## The app and getting it

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| P1 | **Signed programs** for Windows and macOS. Costs money each year; the owner decides | 3 | 2 | 1.0 |
| P2 | **Package managers:** WinGet, Homebrew and Scoop as soon as each accepts us, and `cargo install` from crates.io | 3 | 2 | 0.8 to 1.0 |
| P3 | Macs with Intel, Windows on ARM, and Linux as `.rpm` | 2 | 2 | 1.0 |
| P4 | First start: what was found, what is worrying, and one thing to do next | 3 | 1 | 0.8 |
| P5 | Other languages, Chinese first: a large part of the requests at the two rival apps is in Chinese | 2 | 2 | 1.0 |
| P6 | Screen readers, and everything by keyboard | 2 | 2 | 1.0 |
| P7 | Checked by hand on macOS and Linux | 3 | 1 | 1.0 |
| P8 | Stop a download | 1 | 1 | 0.8 |
| P9 | Edit policies in the app | 2 | 2 | Later |
| P10 | A documentation website | 2 | 2 | 1.0 |
| P11 | A report for bug reports that contains no private data | 2 | 1 | 0.8 |

## Agents

| ID | Feature | Value | Effort | When |
|---|---|---|---|---|
| X1 | Claude Desktop for MCP servers | 3 | 1 | 0.8 |
| X2 | DeepSeek Harness, MiniMax Code, CodeBuddy, WorkBuddy, ZCode, Oh My Pi, MiMo Code, Rovo, after reading the documentation of each | 2 | 2 | 0.9 |
| X3 | Rerun the checks with real agents each week, and open an issue if something changed | 3 | 2 | 0.8 |
| X4 | Test the agents that are only *Documented*. Some need an account | 2 | 2 | Always |
| X5 | Plugins of Cursor, Antigravity and Kiro, if they have a command for it | 2 | 2 | Later |

## What we will not build

| Idea | Why |
|---|---|
| Switching model providers, keys and accounts; sending requests on | CC Switch does it very well, and it is another subject |
| Usage costs and chat history | The same. It would also mean reading private conversations |
| Calling something "safe" | No check can prove it |
| Installing without a person | The promise that makes everything else credible (D-023) |
| A registry of our own | Needs people who moderate it. Git repositories, websites and existing registries are enough |
| Our own format | Agent Skills and Agent Plugins exist |
| Telemetry | D-015 |
