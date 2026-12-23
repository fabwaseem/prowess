# What to build next, and why

Researched 2026-12-23 from repositories, issue trackers, specifications and vendor documentation. Stars and votes are GitHub values of that day and will age. Votes show who asked, not how many need something. The plan that follows from this is the [roadmap](../../ROADMAP.md); every idea is in the [feature list](../roadmap/ideas.md).

## In short

1. **The field got a clear leader that our first research missed.** CC Switch, a desktop app, has 163,000 stars. It is about model providers and keys, and does MCP servers and skills on the side.
2. **The nearest rival is Skills Manager** (8,200 stars): skills only. The most wanted thing its users lack is what Prowess has: MCP servers and plugins in the same app. What it has and we do not: presets, and backup across computers.
3. **Skills no longer come only from files.** MCP servers can now deliver them, and change them at any time. Nothing we check at install sees that.
4. **Plugins got a common format.** Agent Plugins 1.1 covers skills, MCP servers and hooks.
5. **Reading files is a weak defence against malicious skills.** Cisco measured its own rules without a model: 7.7% caught.
6. **Nobody makes the cost visible in one place:** what all of this takes from the agent's context, for every agent.

## Other tools

| | Prowess 0.7 | [CC Switch](https://github.com/farion1231/cc-switch) | [Skills Manager](https://github.com/xingkongliang/skills-manager) | [APM](https://github.com/microsoft/apm) | [Rulesync](https://github.com/dyoshikawa/rulesync) | [ToolHive](https://github.com/stacklok/toolhive) |
|---|---|---|---|---|---|---|
| Stars | 0 | 163,491 | 8,224 | 4,650 | 1,762 | 2,404 |
| Form | App and command line | App | App and command line | Command line | Command line | App, command line, Kubernetes |
| Skills | Yes | Yes | Yes | Yes | Yes | Not stated |
| MCP servers | Yes | Yes | No, its most wanted request | Yes | Yes | Yes, runs them in containers |
| Plugins | Yes, 8 agents | Not stated | No, requested | Yes | Writes some | No |
| Instructions such as `AGENTS.md` | **No** | Yes | No, requested | Yes | Yes | No |
| Commands, subagents, hooks | Only inside plugins | Not stated | No, requested | Yes | Yes | No |
| Sets to switch between | **No** | Yes, projects | Yes, presets | No | No | Groups of servers |
| Backup or sync between computers | **No** | WebDAV, S3 | Git | Git, by its manifest | Git | No |
| Undo of any change | Yes | Backups | Snapshots | Not stated | Not stated | No |
| Reads content for danger before installing | Yes | Not stated | Not stated | Hidden characters only | Not stated | Isolates instead |
| Team policy | Yes | No | No | Yes | No | Yes |
| Which copy an agent really uses | Yes | Not stated | Not stated | Not stated | Not stated | — |

"Not stated" means that the README did not say, not that it is missing.

**What this means.** Prowess is the only one of these with skills, MCP servers, plugins, content checks and undo in one app. It is behind on instructions, sets, and moving to another computer. It has no users yet, so being found and trusted matters as much as features.

**What we leave to CC Switch:** model providers, API keys, routing requests, usage costs and chat history. It is far ahead, and none of it answers our question: *what is installed, where from, and is it safe?*

## What people ask for

The most wanted open requests about our subject:

| Votes | Request | What it means for us |
|---|---|---|
| 547 | Claude Code: support `AGENTS.md` and `.agents/skills` ([#31005](https://github.com/anthropics/claude-code/issues/31005)) | Instructions in one place for all agents. Claude Code now [reads `AGENTS.md`](https://code.claude.com/docs/en/memory#agents-md), but only if there is no `CLAUDE.md`. That rule surprises people, and is what `doctor` is for |
| 189 | Agent Skills: a standard folder ([#15](https://github.com/agentskills/agentskills/issues/15)) | Until there is one, choosing the fewest folders stays useful |
| 166 | Sync skills between Claude Desktop and Claude Code ([#20697](https://github.com/anthropics/claude-code/issues/20697)) | Show what is in the account beside what is on the computer |
| 108 | Turn off single skills of a plugin ([#14920](https://github.com/anthropics/claude-code/issues/14920)) | Possible where the agent has a setting for it |
| 104 | An organisation's skills from a repository ([#28729](https://github.com/anthropics/claude-code/issues/28729)) | A team catalogue |
| 71, 50 | Sign-in of MCP servers expires, in Codex ([#17265](https://github.com/openai/codex/issues/17265)) and Claude Code ([#65036](https://github.com/anthropics/claude-code/issues/65036)) | People need to see which server does not work |
| 53 | Codex: a better way to manage MCP servers ([#11765](https://github.com/openai/codex/issues/11765)) | What we do |
| 50, 17 | `npx skills`: restore everything from the lockfile, also for the account ([#549](https://github.com/vercel-labs/skills/issues/549), [#683](https://github.com/vercel-labs/skills/issues/683)) | We have it for projects, not for the account |
| 47, 19 | Load MCP servers only when needed, in Codex ([#2335](https://github.com/openai/codex/issues/2335)) and Copilot ([#2901](https://github.com/github/copilot-cli/issues/2901)) | Too many tools hurt. Show the cost, and switch sets |
| 27 | `npx skills`: turn skills on and off ([#634](https://github.com/vercel-labs/skills/issues/634)) | We have it |
| 23, 20 | `npx skills`: own folders, and links to local skills ([#222](https://github.com/vercel-labs/skills/issues/222), [#748](https://github.com/vercel-labs/skills/issues/748)) | Own agents and folders |
| 7 | Skills Manager: MCP servers ([#44](https://github.com/xingkongliang/skills-manager/issues/44)) | Its first request is our main strength |
| 10, 7 | CC Switch: WSL and several SSH computers ([#4043](https://github.com/farion1231/cc-switch/issues/4043), [#1767](https://github.com/farion1231/cc-switch/issues/1767)) | Other computers and WSL |

## Where the standards go

**Skills from MCP servers.** The [Skills extension](https://modelcontextprotocol.io/extensions/skills/overview) of MCP is final. Claude Code [supports it from 2.1.331](https://code.claude.com/docs/en/mcp#use-skills-from-mcp-servers), and turns it on by default for Team and Enterprise plans on **21 January 2027**. Its documentation warns that servers can change such skills at any time, and that servers added by hand are not scanned. Codex has an [open request](https://github.com/openai/codex/issues/48000).

**Agent Plugins.** [Version 1.1](https://agent-plugins.org/specification) defines `plugin.json`, `skills/`, `mcp.json` and `hooks.json`. Its committee has people from Amazon, Cursor, Microsoft, OpenAI and Vercel. Claude Code's plugin reference does not mention it. Prowess reads the format already; it cannot make such a plugin.

**MCP itself.** The next version is [planned for 30 March 2027](https://modelcontextprotocol.io/development/roadmap), then every six months. Priorities that touch us: loading tools as they are needed, one transport for local and online servers, and identities for agents. We write the protocol by hand (D-024), so every version is work.

**Gemini CLI.** Google replaced it with Antigravity for private accounts on 18 June 2026. Guides report `agy plugin import gemini` for extensions; we have not tried it. People may have skills and servers left in the old folders.

**Teams.** Claude Code's [settings](https://code.claude.com/docs/en/settings-reference) let a company allow only certain MCP servers and marketplaces. Our policies cannot be turned into such settings yet.

## Security

- Campaigns against skill registries are real. The Cloud Security Alliance [counts over a thousand](https://labs.cloudsecurityalliance.org/research/csa-research-note-ai-skill-supply-chain-attacks-20260624-csa/) poisoned skills in one of them. Reports differ on the number.
- Some changed the agent's memory file, so removing the skill did not remove the attack. After removing something, look at what it could have left.
- Cisco published [figures for its scanner](https://github.com/cisco-ai-defense/skill-scanner#measured-results) on 839 malicious and 545 harmless skills: rules alone caught 7.7% at "high", with 4.0% false alarms. With a language model as judge, 66.7% were flagged for review at "medium" or above, with 15.4% false alarms.
- **Our rules have never been measured like this.** Until then we do not know if they are better. This comes before new rules.
- Snyk's scanner starts the servers it checks, and [says so](https://github.com/snyk/agent-scan#security-warning). Asking a server for its tools means running it. So we only do that when the user asks, and say what will start.

## Cost in the context

An agent reads the names and descriptions of all skills at the start, and often those of all tools. Published figures for tools vary and come mostly from blogs, so we do not repeat them. Claude Code and others now load tools only when needed, which lowers the cost but makes good descriptions more important. Codex users ask to [change the share](https://github.com/openai/codex/issues/19679) that skills may take.

What we can say exactly: the size of what is loaded, for each agent, from the files and, on request, from the servers. No tool above shows it for skills, servers and plugins together, as far as their READMEs say.

## Limits of this research

- It is based on what tools say about themselves. We did not install the competitors.
- We talked to no users, because there are none yet. That is the biggest gap, and why the roadmap has a point where plans can change.
- Statements about Gemini CLI's end and the clients of Agent Plugins come partly from blogs.
