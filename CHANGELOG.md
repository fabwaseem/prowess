# Changelog

Format: [Keep a Changelog](https://keepachangelog.com). Versioning: [SemVer](https://semver.org).

## [Unreleased]

## [0.10.0] - 2026-12-24

0.8.0 and 0.9.0 were not published. What was planned for them is in here.

### Added
- **Tools that change.** Testing an MCP server again shows which of its tools, and of what it tells every agent, say something else than at the last test, line by line. Agents follow these texts, so a server that was fine can become another one that way.
- **Known malicious packages.** "Check packages" and `prowess server check` now also ask [OSV](https://osv.dev), the public list, whether the package of a server was reported as malicious, in the version that you have. Servers that plugins bring are asked about too.
- **Hooks.** The Safety page and `prowess hooks` show the commands that 15 agents run by themselves, outside of plugins, with the scripts they start. They are checked for the same danger signs as skills, and `prowess audit` counts them.
- **How a skill is made.** `prowess inspect`, and the Safety tab in the window, check seven things that anyone can check, such as whether it says when to use it. That says nothing about danger.
- **Skills that compete.** `prowess doctor` and the Health page name skills that are described almost alike, also those in plugins.
- **What is new.** An update shows the titles of the changes to that skill, from the history of its source.
- **Come from another tool.** `prowess init --import`, or a button in the window, writes a `prowess.toml` from the `apm.yml` of Microsoft's APM and the `skills-lock.json` of Vercel's skills. It says what it could not take over.
- **Share a set.** `prowess set share`, or a button at each set, writes what is in it into a folder or file for somebody else. They get it for their own agents, after they have seen what it is.
- **What fits a project.** `prowess recommend`, and a button on the page of a project, now find MCP servers and plugins too, and skills from the public list. Each has the file of the project that is the reason. Nothing about the project is sent anywhere.
- **Write a skill in the app.** *Edit* at a skill of your own opens its instructions, shows them as an agent's reader would see them, and says while you type what is wrong and how much it adds to every conversation. What it said before is kept.
- **Test a skill.** `prowess test`, and *Test* in the editor, ask Claude Code with your own requests whether the skill starts when it should, and not when it should not. It gets only the names and descriptions of the skills you have, so nothing in them is run. It asks you first, because it counts towards your use.
- **Publish.** `prowess publish` checks every skill in a git repository, writes what is new in each since the last version, and tags it. It sends the tag only with `--push`.
- **Make a plugin.** `prowess plugin new`, or a button at each set in the window, makes a plugin out of installed skills and servers: a new folder with the files of Claude Code and of the shared format of agent-plugins.org. Claude Code, Codex and GitHub Copilot install it. Keys are left out, and it says which variables others have to set.
- **A second opinion.** `prowess opinion` and "Ask a model" in the window let Claude Code, or a model of Ollama on your computer, read a skill, a server or a plugin and say what it finds suspicious. Only when you ask, after you have seen what it would read, and without any tools for the model. It is an opinion and changes no result of a check.
- **Keys in the system's safe.** `prowess server protect` and a button in the window move the keys of a server that runs on this computer out of the agent's file, into the Credential Manager, the Keychain or the Secret Service. The agent then starts Prowess, which starts the server with them. `--back` writes them into the file again, and `prowess server keys` lists and deletes what is there.
- **What agents remember.** The Safety page and `prowess memories` show the memories and later tasks that agents write for themselves, for 15 agents, and check them for danger signs.
- **What is left behind.** After you removed something suspicious, the Safety page and `prowess traces` look for its name or website in memories, tasks, hooks, instructions, and what starts with the computer or a terminal. They change nothing.
- **`prowess bom`** lists everything installed as CycloneDX 1.6 or SPDX 2.3, for tools that keep track of what software is made of. Of a server only the host is in it, and never a folder, a command or a key.
- **`pre-commit`**: this repository now offers `prowess-audit`, `prowess-policy` and `prowess-status`. They run the `prowess` that you have.
- **More computers.** The app and the command line for Windows on ARM, and the app as `.rpm` for Fedora.
- **Documentation on the website**, at [prowess.fabwaseem.com/docs](https://prowess.fabwaseem.com/docs): first steps, how to write, test and publish a skill, and every command with its options.
- **`prowess.toml` is stable.** A file of today keeps its meaning in every later version. If that ever has to change, it says `format = 2`, and a version that does not know it stops instead of guessing.
- **Homebrew and Scoop.** Both install the command line from this repository, see the README.
- **Test an MCP server.** Prowess shows what it would start or connect to, and after your yes says whether it works, which tools it has, about how many tokens they take, and why it fails: a missing program, a missing key, a sign-in, or its own last words. It uses none of its tools and stops it again. In the app on the page of a server, and with `prowess server try <name>`.
- **Skills that MCP servers bring.** The same test lists them, checks their files for danger signs and against what the server announced, says which are new, changed or gone since the last test, and shows the rule that keeps Claude Code from using them.
- **Many at once.** Choose several MCP servers or plugins with their boxes, Ctrl or Shift, as you could with skills, and turn them on or off, remove them, give servers to an agent or update plugins with one yes. One that fails does not stop the others in the app. `server share`, `remove`, `enable` and `disable`, and `plugin update`, `remove`, `enable` and `disable`, take several names.
- **Trending.** Sort Discover by what has grown the most for its size in a week, or use `prowess discover --trending`. The numbers for skills come from skills.sh, those for Claude Code plugins from the counts that Anthropic publishes about once a week. For other skills and for MCP servers the daily lists now remember earlier counts, so theirs appear after about a week. Where nothing is known, Trending is not offered.
- **Install from a file.** `prowess install ./downloaded.skill`, or *This computer* on Discover skills, takes the skills from a `.skill`, `.zip` or `.tar.gz` file. They pass the same checks as any other, and the file may be deleted afterwards.
- **Stop a download.** What takes longer than a second in the app has a Stop button, and ends at once with everything it started. Nothing is changed.
- **Instructions.** A new page shows the files that your agents read before they start, such as `AGENTS.md` and `CLAUDE.md`: which agent reads which, which one it passes over, and which is too long for it. Edit them there, compare two, and let all agents know what is in one. Earlier versions are kept and can be put back. In the command line: `prowess instructions`.
- **Take your setup to another computer.** Save puts your skills, MCP servers, plugins, sets and instructions into one file, or into a folder that you can keep in a private repository. Load shows what is new on the other computer and adds it, and replaces nothing. Keys are never in it: it says which ones to set again. In Settings, and as `prowess setup save` and `prowess setup load`.
- **Six more agents.** CodeBuddy, MiniMax Code, Oh My Pi and MiMo Code with skills and MCP servers, DeepSeek Harness and ZCode with skills. The servers of CodeBuddy and Oh My Pi were checked with the real programs, the rest follows their documentation.
- **Your own agents.** Describe a program that Prowess does not know by its folder for skills and its file for MCP servers, and it is treated like the others. *Add an agent* on the Agents page, or `prowess agents add`.
- **Search inside everything you have.** Ctrl K also finds words in the files of your skills and plugins, in your servers and in instructions such as `AGENTS.md`. In a terminal: `prowess grep <words>`. Keys in a line are covered.
- **Favourites, tags and notes.** Mark a skill, server or plugin, give it your own tags and write yourself a note. All three lists can show only those. Nothing of it reaches an agent. In a terminal: `prowess label`.
- The list of MCP servers can be searched, and its title stays readable beside an open panel.
- **Links that open the app.** `prowess://skill/<owner>/<repository>/<skill>` on a website shows that skill in Prowess, after asking you. The same for MCP servers and plugins. A link never installs anything; see [docs/LINKS.md](docs/LINKS.md).
- **Prowess starts once.** Starting it again shows the window that is open already.
- **Plugins in `prowess.toml`.** A project can list the plugins that each agent needs. `prowess install` and the Project page show what is in the missing ones, and the agent installs them after a yes.
- **Sets.** Put skills, MCP servers and plugins that belong to one kind of work under a name, such as Writing, and turn them on and off together. *Use only this* also turns off what just your other sets have. The new page Sets, or `prowess set`, shows what changes before it does. Your account and each project have their own.
- **Agents can suggest MCP servers and plugins.** Until now a connected agent could only ask for skills from your sources. It can now also search the MCP registry and the plugins for your agents, and ask for one. It still installs nothing: you see each request on Home or with `prowess suggestions`.
- **A skill for your agents.** `prowess install fabwaseem/prowess/prowess` teaches an agent to use Prowess instead of editing settings by hand, and to show you the plan before it changes anything.
- **Report a problem.** `prowess report`, or *Report a problem* in the settings, shows a few facts for a bug report: versions, agents, how many of each kind, and which health checks failed. No names, folders, addresses or accounts, and nothing is sent.
- **Give skills to an agent.** `prowess give pdf docx --agent codex`, or *Give to* for the chosen skills. They are copied as they are, without a download or an update by the way.
- **Servers that nobody looks after any more.** `prowess server check`, or *Still maintained?* on the MCP servers page, asks npm or PyPI about the packages of your servers and GitHub about their source, and says which are deprecated, archived or blocked, in the words of their publisher. It asks only when you tell it to, and leaves out packages that may come from a private index. `server list`, `doctor` and the app show the answers from then on.
- **From Gemini CLI to Antigravity.** `prowess migrate gemini-cli antigravity`, or a button on the Agents page, gives Antigravity the skills and MCP servers that it lacks. Gemini CLI keeps everything, nothing that Antigravity has is replaced, and it is undone in one step. What cannot come along is listed with the reason. The command works between any two agents.
- **Claude Desktop.** Its MCP servers are listed, checked, tested, shared, added and removed like those of every other agent. Its file takes only programs, so Prowess says where a website goes instead, and that the app has to be restarted. It has no folder for skills, so it is not offered any.
- **A first start.** The app begins with what was found on this computer, what stands out, and what to do next, the most important first: danger signs, something broken, more skills than an agent has room for, and servers that have not passed a test. It stays until you go to Home, and can be shown again from the command palette. In a terminal: `prowess start`.
- **Context cost.** How much each skill, MCP server and plugin adds to what an agent reads at the start of every conversation, for each agent, the largest first. It warns when Claude Code or Codex has more skills than its list has room for, and so leaves some out. A server is counted once it was tested. In the app on the new page Context, and with `prowess context`.

### Fixed
- The command line for Linux did not start on Ubuntu 22.04 and Debian 12, because it was built on a newer system. The one inside the desktop app was not affected.
- Some buttons told a screen reader something else than what is written on them. Every page is now checked for this in the tests.
- `prowess` built without optimisation crashed at the start on Windows. Released versions were not affected.

## [0.7.0] - 2026-12-23

### Added
- 21 more agents, 30 in all: Antigravity, Kilo Code, Kiro, Amp, Goose, JetBrains Junie, Factory Droid, Qwen Code, OpenClaw, Hermes Agent, Pi, Augment, OpenHands, Kimi Code, Grok Build, Mistral Vibe, Qoder, Crush, Zed, Warp and Trae. Skills and MCP servers work for each of them.
- Plugins of Factory Droid, Qwen Code, Grok Build and Qoder: see, find, install and remove them, and turn them on and off where the agent can.
- The real logo of every agent, in the whole app.
- MCP servers in YAML settings, for Goose and Hermes. Comments and everything else in the file stay as they are.

### Changed
- **The licence is now AGPL-3.0.** Versions up to 0.6.2 were released under the MIT licence, and those copies stay under it.
- Only agents that are installed are shown and chosen: those with a program, a desktop app or an editor extension. Settings left behind by a removed agent no longer count. Agents you turned on yourself stay.
- Programs are found in more places, such as Homebrew, npm, Bun and nvm folders. That matters for the app on a Mac, which knows few of them by itself.
- With more than six agents, the filters on Skills and Plugins are one dropdown.
- Cursor: the skill folders now follow its documentation.

### Fixed
- Agents whose plugins Prowess does not manage show a dash instead of 0.

## [0.6.2] - 2026-12-23

0.6.0 and 0.6.1 were not published. What they had is in here.

### Added
- Home: skills, MCP servers and plugins side by side, what needs you, what each agent has, and the latest changes.
- Discover MCP servers: every server of the official registry, by GitHub stars, with topics, sorting, and filters for verified publishers, no key needed and online. Stars count only if the publisher owns the repository.
- Discover plugins is a page of its own, with topics, sorting, install counts and "Not installed".
- `prowess discover` looks through skills, MCP servers and plugins at once.
- Ctrl K finds servers and plugins too, and searches the Discover pages.
- History lists the changes to MCP servers, and undoes the newest one.

### Changed
- The app is now equally for skills, MCP servers and plugins. The sidebar has the same places for each under Installed and Discover, and the filters for skills moved from it to the Skills page.
- What you search for stays when you go from one Discover page to another.
- Agents and the status bar count servers and plugins as well.
- A server that is only called `mcp` in the registry gets the name of its publisher.
- The app opens with what it showed last, and looks for changes behind that. Nothing is locked meanwhile.
- The files of skills and plugins are read again only if one of them changed. Looking at everything takes milliseconds instead of seconds, above all after a start of the computer.
- A skill with thousands of files opens at once, and so does each of its files.
- Agents are found several times faster, in the app and on the command line.
- Agents: a short table with one line for each agent. Its folders, settings and program show when you open it, and agents that are not on this computer are folded away.
- Settings: grouped lines with what a setting does on the left and the control on the right.

### Fixed
- A page always opens at its top. It could open halfway down if the page before was scrolled.

## [0.5.0] - 2026-12-23

### Added
- Plugins of Claude Code, Codex, GitHub Copilot, Gemini CLI and OpenCode: a page in the app and `prowess plugin` list what is installed, what each one brings (skills, commands, subagents, hooks, MCP servers, connectors, programs), and turn plugins on and off.
- Find and install plugins from the lists of Anthropic, OpenAI and GitHub, Gemini's gallery, and the marketplaces you have added. Prowess shows the contents and danger signs of a plugin first. The agent then installs it with its own command, and Prowess compares the files with what you were shown.
- Plugins are part of the Safety page, where their signs can be marked as safe.
- Connectors of plugins are shown, with a link to the page of your online account where they are managed. OpenCode plugins, and those of your online account, are shown but not changed.
- Policies count for plugins: sources, `pin`, `fail-on` and `agents`.

### Changed
- Discover shows the most installed skills within seconds and fetches the full list meanwhile. The full list has grown to 12 MB, which took too long for slow connections.

### Fixed
- Long names on the cards in Discover were cut off on both sides.

## [0.4.0] - 2026-12-23

### Added
- Discover and `popular` list every skill that skills.sh has counted, not only the 500 most installed. More of them load as you scroll, the topics are a list with their numbers, and the filters stay in reach. Searching happens on your computer.
- Danger signs can be marked as safe, one at a time or all of a skill. They no longer warn, and come back if the file or the server changes. Policies, and the question before something critical is installed, stay as strict as before.
- The packages of the app bring the `prowess` command line along. On Windows and Linux every new terminal finds it.

### Changed
- A skill may have up to 10,000 files and 250 MB, instead of 2,000 and 50 MB. Some popular ones had grown past that and could no longer be updated.
- Large skills are written and checked several files at a time.
- Health shows its last result at once and checks again behind it. Folders that several agents share are read only once.
- The page for connecting agents names the full path of the command line if a terminal would not find it.

## [0.3.1] - 2026-12-23

### Changed
- Skills open much faster in Discover. The instructions of skills on GitHub show at once, while the other files are fetched and checked, and only the files of that skill are downloaded. Installing is possible when everything is checked. What was looked at in the last ten minutes opens without a download.
- A click outside closes every dialog, like Escape does.

## [0.3.0] - 2026-12-23

### Added
- MCP servers in `prowess.toml`, under `[servers]`. `install` gives them to every agent of the project, in one step with the skills, and `rollback` takes both back. Adding and removing servers keeps the file up to date.
- `audit` checks the MCP servers too, also for SARIF, and exits 4 for serious danger signs in them.
- Rules for MCP servers in policies: which are allowed or blocked, exact versions, and how much risk.
- `status` tells which servers are not as `prowess.toml` says.
- `doctor` finds servers whose program is missing, variables that are not set, and agents with different servers under one name.
- In the app: servers on the Project, Safety and Health pages, and in the plan for a project.

### Fixed
- On Windows, the app opened a terminal window for every `git` command it ran, and the windows could stay open.
- Removing a skill from the user account failed in the app, and with `remove --all-copies`, if Prowess managed it. Nothing was lost, because the change was taken back.
- A link to a skill is no longer called a second copy in the app.

### Changed
- The JSON of `audit`, `status` and `install` has `servers` as well. A broken rule names either a `skill` or a `server`.

## [0.2.0] - 2026-12-23

### Added
- MCP servers: `server list`, `search`, `show`, `add`, `share`, `remove`, `disable`, `enable`, `history` and `undo`, for eight agents, and a page in the app. Servers come from the official registry, from pasted instructions, or from another agent.
- Popular skills: Discover lists the most installed ones, with topics, filters and sorting. On the command line: `popular`.
- Skills and MCP servers that belong together are shown together, and can be removed and restored as one. On the command line: `remove --with-servers`.
- The app takes over skills of other tools by itself if they are exactly what their source has. It can be turned off in Settings.
- `remove --all-copies`, for skills that other tools or you have put there. In the app every skill can be removed.
- `doctor --fix` deletes links to skills that no longer exist. Health in the app has a button for it.
- Code is in colour wherever the app shows it.
- A GitHub Action that checks the skills of a repository.
- `mcp`, with which an agent can search your sources and suggest skills, and `suggestions` to answer it.
- `create` and `pack`, for people who write skills.
- Packages of the desktop app for Windows, macOS and Linux. It updates itself, when you agree.
- `source add` takes websites, so `search` and `recommend` cover them.
- An early desktop app: see, compare, install, share between agents, and undo.

### Fixed
- Removing a skill left dead links behind in the folders of other agents. They now go with it, and `rollback` brings them back.
- A skill that was there twice showed as two rows on top of each other.
- Every page of the app uses the whole width.
- One skill that is too large no longer stops `audit` of its whole source.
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
