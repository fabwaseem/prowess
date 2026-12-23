# Security

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on this repository. Please do not open a public issue.

## What a skill can do

A skill is text that an agent treats as instructions, plus files it may run. Installing one gives its author influence over a program that can already read your files and run commands. **Prowess controls what gets installed. It does not control what your agent does with it.**

## Threat model

| Threat | Defence | Remaining risk |
|---|---|---|
| Path traversal, absolute paths, Windows device names, case collisions | Every path validated before writing, on every OS | — |
| Symlink escape | Links in a skill are followed only to a file inside the same skill; anything else is refused | — |
| A cloned project whose `.claude/skills` links elsewhere | Project targets must resolve inside the project | A race by a local attacker with write access |
| Code execution while fetching | No checkout, hooks, filters or submodules; only `https`, `ssh` and `file` | Bugs in `git` itself |
| Option injection through a ref or URL | Refs and URLs starting with `-` rejected | — |
| Upstream rewrites a tag or branch | Commit and checksum in the lockfile; moved tags reported | The first install trusts what it sees |
| Tampering with installed files | `status` compares checksums | Someone who can edit the lockfile too |
| A changed file is given its old size and time | `status`, `audit` and every install or update read the content | The app's list, Safety and Health go by size and times, and would not show it |
| Oversized content | Caps on file count, file size and total | The download itself has no size limit, only a time limit |
| Hidden instructions (bidi, tag characters) | Critical finding, blocks install | — |
| Malicious visible instructions | Findings with evidence | **Novel wording will be missed** |
| Another tool's lockfile names a hostile path or source | Checked like any typed source; files must match it exactly | — |
| A skill requires something hostile | Required skills are shown, audited and checked by policy like any other; they must name a repository, never a local path | You approve the whole plan, so read it |
| A project tries to loosen a policy | Each policy is checked on its own; exceptions count only for the policy they are written in | Someone who controls the computer can remove the policy |
| A website serves a hostile archive | Unpacked in memory with limits on size and number of files; links, devices and unsafe paths are refused | — |
| A website swaps a file | HTTPS only, and the file must match the checksum in the site's index; the lockfile keeps our own checksum | Whoever controls the site controls both, so this does not prove who wrote a skill |
| Name confusion | No implicit registry; an install always names its source | A lookalike owner name |
| A hostile text makes a connected agent install something | `prowess mcp` has no tool for it; a person sees each suggestion, with its findings, and approves the plan | An agent that may also run commands can call `prowess` itself, with `--yes`. Do not allow that without being asked |
| A hostile text makes a connected agent send data out through us | Tools take only names from sources the user has added and from the two public lists, never an address. Those lists are downloaded whole, so nobody learns what was searched for | — |
| Skill text reaches the agent through a search result | Marked as data, invisible characters escaped, findings given without the text that was found | A description can still try to persuade |
| Someone offers the desktop app a hostile update | Fetched over HTTPS and signed with a key that only the publisher has; a file for another version is refused, so an old one cannot be passed off as new | Someone who steals the key, or the publisher |
| A server from the MCP registry or from pasted text runs a hostile program | Prowess starts nothing unless you ask it to test the server. The plan shows the exact command, says whether it runs on this computer, and points out open versions, shells and unencrypted addresses; critical findings need a second yes | The registry proves who published a name, not that it is good. **A server can do whatever you can do** |
| A cloned project lists a hostile server in `prowess.toml` | Nothing is installed before you see the exact command or address and agree. An organisation can allow only certain servers | `--yes` and `--frozen` agree for you |
| A server is dressed up as an allowed package | Only the plain way of starting a package counts; other registries, aliases, unknown options and programs from folders do not match an `allow` list | A package can be bad itself |
| A server that you test does harm | It starts only after you have seen the exact command and agreed. It gets the variables of its own entry and the few that every program needs, not your other keys. No tool is called. It is ended afterwards, with what it started. A policy can forbid it, and an agent cannot ask for it through `prowess mcp` | While it runs, it can do what you can do. On Windows, something it started can stay if the server itself ends first |
| A server brings a skill with hostile instructions, or changes it later | A test reads the skills, audits every file, compares them with what the server announced, and says what is new or changed since the last test | The server can change them right after the test, need not list all of them, and can show others to other clients |
| A server sends back a key that it was given | Keys are covered in everything that is shown, and only addresses, names and checksums of its skills are kept | A key shorter than 8 characters, or in another form, is not recognised |
| A plugin runs a command by itself, or brings code into the agent | Hooks, code, programs and servers are listed before the install, and every file is audited. Critical findings need a second yes; a policy can forbid sources or agents | **A plugin can do whatever the agent can.** `--yes` agrees for you |
| A plugin changes between the look and the install | Installed files are compared with those that were shown, and differences are reported | The plugin is installed by then. For Claude Code, Codex and Copilot, the agent chooses the commit |
| A list of plugins has a name that is really an option or a command | Only plain letters and signs are allowed, and never a `-` at the start | — |
| A plugin on a public list looks reviewed | Each list says who keeps it, and that being on it is no proof | Popular does not mean safe |
| A key ends up in a file that is shared, or in our output | Keys are written as variables where the agent can read them, and never printed or sent to the window | A key you put into a file yourself stays there until you change it or `server protect` moves it into the system's safe. There, programs that run as you may still be able to ask for it. Keys of websites and in commands cannot be moved |
| A saved setup is given away or pushed with keys in it | Every value of a server that is not clearly harmless is replaced by a variable; a server with what looks like a key in its command or address is left out | Your own skills and instructions are copied as they are. Look through them |
| A setup from somebody else is hostile | Names, paths and sources are checked like those of a lockfile. You see each skill, command and address first, critical findings need a second yes, and nothing that is there is replaced | It can still add a bad server or instruction that you agree to |
| An MCP server changes what its tools say after you agreed to them | The next `server try` shows every changed line | Prowess does not run the server by itself, so it sees nothing between two tests. What changes with the arguments of a call is not seen at all |
| A skill runs something while it is tested | The test gives Claude Code only stand-ins with the names and descriptions, in an empty folder, with no tool but the one that starts skills | A description itself is read by the model |
| A skill fools the model that is asked for an opinion | The model gets no tools and no settings, is told what is material and what is not, and its answer changes nothing | It can still say that something bad is fine. That is why it is shown as an opinion |
| Something stays behind after a bad skill, server or plugin was removed | `traces` looks in memories, tasks, hooks, instructions and what starts by itself | It has to be spoken of by the name you look for. Databases, scheduled tasks of the system and `crontab` are not looked at |
| A website opens the app with a link, to get something installed | A link holds only plain names; anything else is ignored. The window asks before it reads the source, says that Prowess did not choose it, and an install needs a plan and a yes as always | You may trust it because Prowess shows it |
| Instructions of a cloned project lead to other files | A link that leads out of the project is neither read nor written, and only files that an agent reads can be named | — |
| Changing an agent's settings breaks them | Edited as text, read again before saving, refused if the file cannot be understood, undone if a later file fails | A change that the agent makes at the same moment |
| The list of popular skills is manipulated | It only offers names and addresses. An install fetches from the source, checks it and shows a plan as always | Install counts can be inflated |
| Someone publishes a server and points to a famous repository, to look popular | Stars and *verified* are shown only if the owner of the repository is proven to be the publisher: the same GitHub name, or the website of the GitHub organisation | Stars can be bought |
| The list of MCP servers is manipulated | It only offers names. What a server runs is asked of the registry when you choose it, and shown in the plan | — |
| A popular skill has the same name as one of yours | It is taken over only if every file is identical | — |
| Control codes in skill text or server messages | Escaped before printing | — |
| Secrets in output | URLs with embedded credentials are refused; evidence that looks like a secret is masked | — |

Not defended: a compromised machine, a malicious `git`, or an agent that is itself unsafe.

## Static analysis

`prowess audit` runs locally over every text file in a skill, prose included. It never executes anything and never sends anything.

Each finding has a rule ID, severity, confidence, location, evidence, impact and a recommendation.

| Severity | Meaning | On install |
|---|---|---|
| Critical | Almost no benign use | Blocks unless `--allow-critical` |
| High | Dangerous if unintended | Shown first; `audit` exits 4 |
| Medium | Worth reading | Shown |
| Low, Info | Context | Counted |

**Severity** is how bad it would be. **Confidence** is how likely the pattern means what we think. A skill that documents `curl … | sh` for a legitimate installer triggers the same rule as one that abuses it.

One rule looks at the whole skill: `reads-and-sends` fires when it reads credentials and also sends data. On 144 public and private skills on 2026-12-22 it raised no false alarm. No known malicious skill was in that set, so this says nothing about how much it catches.

### Limits

- A clean report means *no known pattern matched*. It does not mean safe.
- Rules match text. They do not follow data through a program or understand intent.
- Published work found static patterns alone had very low precision for truly malicious skills. Treat findings as places to look.
- Binary files are reported, not analysed.

## Trust decisions that stay yours

Prowess never marks a source as trusted, never awards a badge of its own, and never treats stars or popularity as evidence of safety. *Verified* next to an MCP server repeats what GitHub says about an organisation's identity, nothing more.

## Later phases

Digest-verified registries (5), signatures and provenance (7). If running scripts is ever added, it will need explicit permission each time, and the documentation will state what the isolation does not cover.
