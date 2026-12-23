# Commands

What `prowess help <command>` says about each one. This page is made from the program itself.

Every command also takes `--json` (print one JSON document instead of text), `--quiet` (only results and errors) and `--verbose` (more detail).

## `prowess start`

New here? Show what your agents have, what stands out, and what to do next.

```text
Usage: prowess start
```

## `prowess report`

Show what helps to understand a bug, without names, folders or anything private.

```text
Usage: prowess report
```

## `prowess set`

Turn skills, MCP servers and plugins on and off together.

```text
A set is a name for some of what you have. `only` turns one set on, and off what just the
other sets have. Whatever is in no set stays as it is.

Usage: prowess set [OPTIONS] [COMMAND]

Commands:
  list    List the sets, and what is on
  create  Make a set of things that are installed
  add     Put more into a set
  take    Take something out of a set; it stays installed
  delete  Forget a set; what is in it stays as it is
  share   Write a set of your account into a folder or file for somebody else
  on      Turn on everything in a set
  off     Turn off everything in a set
  only    Turn this set on, and off what only other sets have
  help    Print this message or the help of the given subcommand(s)

Options:
  -g, --global
          Use your user account instead of the current project

Examples:
  prowess set create writing --skills docx,pdf --servers notion
  prowess set create now --current
  prowess set only writing --global
```

## `prowess set list`

List the sets, and what is on.

```text
Usage: prowess set list [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess set create`

Make a set of things that are installed.

```text
Usage: prowess set create [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
      --skills <SKILLS>


      --servers <SERVERS>


      --plugins <PLUGINS>
          As in `plugin list`, with or without the marketplace

      --current
          Everything that is turned on now

  -g, --global
          Use your user account instead of the current project
```

## `prowess set add`

Put more into a set.

```text
Usage: prowess set add [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
      --skills <SKILLS>


      --servers <SERVERS>


      --plugins <PLUGINS>
          As in `plugin list`, with or without the marketplace

  -g, --global
          Use your user account instead of the current project
```

## `prowess set take`

Take something out of a set; it stays installed.

```text
Usage: prowess set take [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
      --skills <SKILLS>


      --servers <SERVERS>


      --plugins <PLUGINS>
          As in `plugin list`, with or without the marketplace

  -g, --global
          Use your user account instead of the current project
```

## `prowess set delete`

Forget a set; what is in it stays as it is.

```text
Usage: prowess set delete [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess set share`

Write a set of your account into a folder or file for somebody else.

```text
Whoever gets it runs `prowess setup load` and sees what is in it first. Keys are left out.
What exists only here is copied as it is.

Usage: prowess set share [OPTIONS] <NAME> <TO>

Arguments:
  <NAME>


  <TO>


Options:
  -g, --global
          Use your user account instead of the current project

Example:
  prowess set share writing writing-set      a folder, to put into a repository
  prowess set share writing writing.tar.gz   one file
```

## `prowess set on`

Turn on everything in a set.

```text
Usage: prowess set on [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

  -g, --global
          Use your user account instead of the current project
```

## `prowess set off`

Turn off everything in a set.

```text
Usage: prowess set off [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

  -g, --global
          Use your user account instead of the current project
```

## `prowess set only`

Turn this set on, and off what only other sets have.

```text
Usage: prowess set only [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

  -g, --global
          Use your user account instead of the current project
```

## `prowess grep`

Search what is installed, also inside the files.

```text
Looks in skills, MCP servers, plugins, instructions such as AGENTS.md, and your own tags
and notes. All the words have to be in one line.

Usage: prowess grep [OPTIONS] <WORDS>...

Arguments:
  <WORDS>...


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess label`

Mark favourites, and add your own tags and notes.

```text
Only you and Prowess see them. They stay if the thing is removed.

Usage: prowess label [OPTIONS]

Options:
      --skills <SKILLS>


      --servers <SERVERS>


      --plugins <PLUGINS>
          As in `plugin list`, with or without the marketplace

      --favourite


      --no-favourite


      --tag <TAG>
          Add tags

      --untag <UNTAG>
          Take tags away

      --note <NOTE>
          Replace the note; an empty one deletes it

      --tagged <TAGGED>
          List only what has all of these tags

  -g, --global
          Use your user account instead of the current project

Examples:
  prowess label --skills pdf,docx --favourite --tag work
  prowess label --servers linear --note "Only for the shop"
  prowess label --tagged work
```

## `prowess instructions`

See and share what your agents read first, such as AGENTS.md.

```text
Each agent looks for files with other names. This shows which one reads which, and lets
them all know the same.

Usage: prowess instructions [OPTIONS] [COMMAND]

Commands:
  list     List the files, and which agent reads which
  show     Print one
  compare  Show what is different between two
  share    Let other agents know what is in one file
  undo     Put back what was there before the last change, or before the one named
  help     Print this message or the help of the given subcommand(s)

Options:
  -g, --global
          Use your user account instead of the current project

Examples:
  prowess instructions
  prowess instructions share AGENTS.md
  prowess instructions compare AGENTS.md CLAUDE.md
```

## `prowess instructions list`

List the files, and which agent reads which.

```text
Usage: prowess instructions list [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess instructions show`

Print one.

```text
Usage: prowess instructions show [OPTIONS] <FILE>

Arguments:
  <FILE>


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess instructions compare`

Show what is different between two.

```text
Usage: prowess instructions compare [OPTIONS] <ONE> <OTHER>

Arguments:
  <ONE>


  <OTHER>


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess instructions share`

Let other agents know what is in one file.

```text
Usage: prowess instructions share [OPTIONS] <FILE>

Arguments:
  <FILE>


Options:
  -a, --agent <AGENT>
          Only these agents, instead of all that are on this computer

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

  -g, --global
          Use your user account instead of the current project
```

## `prowess instructions undo`

Put back what was there before the last change, or before the one named.

```text
Usage: prowess instructions undo [OPTIONS] [CHANGE]

Arguments:
  [CHANGE]


Options:
  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

  -g, --global
          Use your user account instead of the current project
```

## `prowess setup save`

Write it to a folder, or to a file that ends with .tar.gz.

```text
Usage: prowess setup save <PATH>

Arguments:
  <PATH>
```

## `prowess setup load`

Add what is not here yet; nothing that is here is replaced.

```text
Usage: prowess setup load [OPTIONS] <FROM>

Arguments:
  <FROM>
          A folder, a file or a repository

Options:
  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --allow-critical
          Go ahead despite critical security findings
```

## `prowess init`

Start a prowess.toml with the skills and MCP servers that are installed here.

```text
With --import, also with what the apm.yml of Microsoft's APM or the skills-lock.json of
Vercel's skills in this folder asks for. Their files stay as they are.

Usage: prowess init [OPTIONS]

Options:
  -a, --agent <AGENT>
          The agents this project installs for

      --import
          Take over apm.yml and skills-lock.json
```

## `prowess install`

Install skills from a source, or what prowess.toml or prowess.lock lists.

```text
Usage: prowess install [OPTIONS] [SOURCE] [SKILLS]...

Arguments:
  [SOURCE]
          owner/repo, owner/repo/skill, a git URL, web:example.com, a folder such as
          ./skill, or an archive such as ./skill.zip

  [SKILLS]...
          Skills to take from the source

Options:
      --all
          Take every skill in the source

  -a, --agent <AGENT>
          Agents to install for [default: those chosen with `agents --set-default`, or
          found on this computer]

      --frozen
          Install exactly what the lockfile lists, without asking; fail if there is none

      --prune
          Remove skills that prowess.toml does not list

  -r, --recursive
          Every project at or below the current folder

      --allow-critical
          Go ahead despite critical security findings

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

Examples:
  prowess install anthropics/skills/pdf
  prowess install owner/repo@^1.2 --all --agent claude,codex
  prowess install ./my-skill --global
  prowess install ./downloaded.skill
  prowess install                 what prowess.toml or prowess.lock lists
  prowess install --frozen        the same in CI, without questions
```

## `prowess adopt`

Take over skills that `npx skills` or `gh skill` installed.

```text
Usage: prowess adopt [OPTIONS] [NAMES]...

Arguments:
  [NAMES]...
          Only these skills

Options:
  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

      --deep
          Look for older versions through 5,000 commits instead of 100

      --allow-critical
          Go ahead despite critical security findings
```

## `prowess migrate`

Give one agent the skills and MCP servers that another one has.

```text
Usage: prowess migrate [OPTIONS] <FROM> <TO>

Arguments:
  <FROM>
          The agent that has them

  <TO>
          The agent that gets them

Options:
  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

      --allow-critical
          Go ahead despite critical security findings

The first agent keeps everything it has.

Example:
  prowess migrate gemini-cli antigravity --global
```

## `prowess give`

Give installed skills to more agents, as they are now.

```text
Usage: prowess give [OPTIONS] --agent <AGENT> <NAMES>...

Arguments:
  <NAMES>...


Options:
  -a, --agent <AGENT>
          The agents that get them

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

      --allow-critical
          Go ahead despite critical security findings
```

## `prowess disable`

Take skills away from the agents without forgetting them.

```text
Usage: prowess disable [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess enable`

Put disabled skills back.

```text
Usage: prowess enable [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

      --allow-critical
          Go ahead despite critical security findings
```

## `prowess remove`

Remove installed skills.

```text
Usage: prowess remove [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
      --all-copies
          Also remove copies that other tools or you have put there

      --with-servers
          Also remove the MCP servers that go with them

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess update`

Update skills to the newest version their source allows.

```text
Usage: prowess update [OPTIONS] [NAMES]...

Arguments:
  [NAMES]...
          Only these skills

Options:
  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

      --allow-critical
          Go ahead despite critical security findings
```

## `prowess outdated`

Show which skills have updates.

```text
Usage: prowess outdated [OPTIONS] [NAMES]...

Arguments:
  [NAMES]...


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess list`

List installed skills, and how many MCP servers and plugins there are.

```text
Usage: prowess list [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess tree`

Show installed skills and the skills they need.

```text
Usage: prowess tree [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess why`

Show why a skill is installed.

```text
Usage: prowess why [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess info`

Show everything known about an installed skill.

```text
Usage: prowess info [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess inspect`

Look at a source without installing anything.

```text
Usage: prowess inspect <SOURCE>

Arguments:
  <SOURCE>
          A repository, a skill in one, or a folder
```

## `prowess status`

Check that skills match the lockfile, and MCP servers prowess.toml.

```text
Usage: prowess status [OPTIONS]

Options:
  -r, --recursive
          Every project at or below the current folder

  -g, --global
          Use your user account instead of the current project
```

## `prowess audit`

Look for danger signs in skills and MCP servers.

```text
Usage: prowess audit [OPTIONS] [TARGET]

Arguments:
  [TARGET]
          An installed skill, a source or a folder; everything installed if omitted

Options:
      --fail-on <SEVERITY>
          Lowest severity that makes the command fail

          [default: high]
          [possible values: info, low, medium, high, critical]

      --sarif <FILE>
          Also write the results as SARIF, for GitHub code scanning

  -g, --global
          Use your user account instead of the current project
```

## `prowess hooks`

Show the commands that agents run by themselves, and check them.

```text
Hooks in the settings of each agent. Those of plugins are shown with the plugin.

Usage: prowess hooks [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess memories`

Show what agents have written down by themselves.

```text
Memories, and tasks that they do later. What is only on a server or in a database is not
in it.

Usage: prowess memories [OPTIONS]

Options:
  -g, --global
          Only your user account, not the current project
```

## `prowess opinion`

Ask a model what it thinks of an installed skill, server or plugin.

```text
Without a name it lists who can be asked: Claude Code, and models of Ollama on this
computer. The model gets no tools. Its answer is an opinion, and no check.

Usage: prowess opinion [OPTIONS] [NAME]

Arguments:
  [NAME]


Options:
      --server
          It is an MCP server

      --plugin
          It is a plugin

  -a, --agent <AGENT>
          Whose, if several agents have different ones

      --with <MODEL>
          Who is asked, as listed without a name

  -y, --yes
          Do not ask before it is sent

  -g, --global
          Use your user account instead of the current project
```

## `prowess traces`

Look for what is left of something after it was removed.

```text
Searches memories, tasks, hooks, instructions, and what starts with the computer or a
terminal. Changes nothing.

Usage: prowess traces <NAMES>...

Arguments:
  <NAMES>...
          A name, a website, a file: anything it could be spoken of by
```

## `prowess bom`

List everything installed as CycloneDX or SPDX, for other tools.

```text
Such a list, an SBOM, says what is there and where it came from. No folders and no
commands are in it.

Usage: prowess bom [OPTIONS]

Options:
      --format <FORMAT>
          Possible values:
          - cyclonedx: CycloneDX 1.6
          - spdx:      SPDX 2.3

          [default: cyclonedx]

  -o, --out <FILE>
          Write it to this file

  -g, --global
          Your user account instead of the current project
```

## `prowess policy`

Check that installed skills and MCP servers are allowed by the policies.

```text
Usage: prowess policy [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project

  -r, --recursive
          Every project at or below the current folder
```

## `prowess validate`

Check skill folders against the Agent Skills specification.

```text
Usage: prowess validate [PATHS]...

Arguments:
  [PATHS]...
          [default: .]
```

## `prowess rollback`

Undo a change.

```text
Usage: prowess rollback [OPTIONS] [ID]

Arguments:
  [ID]
          Number from `history`; the latest change if omitted

Options:
  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess history`

List past changes.

```text
Usage: prowess history [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess doctor`

Find problems, including which copy of a skill each agent uses.

```text
Usage: prowess doctor [OPTIONS]

Options:
      --fix
          Also delete links to skills that no longer exist

  -y, --yes
          Do not ask for confirmation
```

## `prowess context`

Show how much each skill, server and plugin adds to what an agent reads at the start.

```text
In a project, what you have for your account counts too, because the agent reads both.
Nothing is started: a server is counted once `prowess server try` has asked it.

Usage: prowess context [OPTIONS]

Options:
  -a, --agent <AGENT>
          Only these agents, instead of all that are on this computer

      --all
          Show everything, not only what adds the most

  -g, --global
          Use your user account instead of the current project
```

## `prowess agents`

List supported agents and which are on this computer.

```text
Usage: prowess agents [OPTIONS]
       prowess agents <COMMAND>

Commands:
  add     Describe a program that Prowess does not know, so that it gets skills and MCP
          servers too
  remove  Forget one that you described; its files stay
  help    Print this message or the help of the given subcommand(s)

Options:
      --set-default <AGENTS>
          Install for these when --agent is not given

      --clear-default
          Go back to installing for the agents found on this computer

      --project
          Keep that choice in this project's prowess.toml, for everyone who works on it
```

## `prowess agents add`

Describe a program that Prowess does not know, so that it gets skills and MCP servers too.

```text
Usage: prowess agents add [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
      --skills <FOLDER>
          Its folder for skills, below your home folder

      --project-skills <FOLDER>
          The same inside a project

      --servers <FILE>
          Its JSON file with `mcpServers`, below your home folder

      --project-servers <FILE>
          The same inside a project

      --variables
          It replaces ${NAME} in that file with the variable

Example:
  prowess agents add "My Tool" --skills ~/.mytool/skills --servers ~/.mytool/mcp.json
```

## `prowess agents remove`

Forget one that you described; its files stay.

```text
Usage: prowess agents remove <ID>

Arguments:
  <ID>
```

## `prowess discover`

Find skills, MCP servers and plugins, the most popular first.

```text
Usage: prowess discover [OPTIONS] [WORDS]...

Arguments:
  [WORDS]...
          Only those with all of these words

Options:
      --only <ONLY>
          Only these kinds

          [possible values: skills, servers, plugins]

      --trending
          What has grown the most for its size in the last week counted

      --limit <LIMIT>
          Most results to show of each kind

          [default: 5]

Examples:
  prowess discover postgres
  prowess discover --only servers
  prowess discover --trending
  prowess discover review --only skills,plugins --limit 20
```

## `prowess search`

Search the sources of skills you added.

```text
Usage: prowess search [OPTIONS] <WORDS>...

Arguments:
  <WORDS>...


Options:
      --limit <LIMIT>
          Most results to show

          [default: 20]
```

## `prowess popular`

List the most installed skills, from skills.sh.

```text
Usage: prowess popular [OPTIONS] [WORDS]...

Arguments:
  [WORDS]...
          Only those with all of these words

Options:
      --limit <LIMIT>
          Most results to show

          [default: 20]
```

## `prowess recommend`

Find skills, MCP servers and plugins that fit this project, judging by its own files.

```text
Reads which packages it uses, and looks for them in your sources and in the public lists.
Nothing about the project is sent anywhere.

Usage: prowess recommend [OPTIONS]

Options:
      --limit <LIMIT>
          Most results to show for each technology

          [default: 3]
```

## `prowess source add`

Add a repository, or a website such as web:example.com, to the search catalogue.

```text
Usage: prowess source add <SOURCE>

Arguments:
  <SOURCE>
```

## `prowess source list`

List added sources.

```text
Usage: prowess source list
```

## `prowess source remove`

Remove a source from the catalogue; installed skills stay.

```text
Usage: prowess source remove <SOURCE>

Arguments:
  <SOURCE>
```

## `prowess source refresh`

Fetch the latest skill lists.

```text
Usage: prowess source refresh
```

## `prowess clean`

Delete downloaded repositories, and old backups if asked.

```text
Usage: prowess clean [OPTIONS]

Options:
      --backups
          Also delete backups, so that only the latest change can be undone

  -y, --yes
          Do not ask for confirmation
```

## `prowess create`

Start a new skill in a folder of its own.

```text
Usage: prowess create [OPTIONS] --description <DESCRIPTION> <NAME>

Arguments:
  <NAME>
          Lowercase letters, digits and hyphens, as in `release-notes`

Options:
  -d, --description <DESCRIPTION>
          What it does and when an agent should use it

      --in <FOLDER>
          The folder to create it in

          [default: .]
```

## `prowess test`

Try whether a skill starts when it should, and not when it should not.

```text
Asks Claude Code, which gets the names and descriptions of the skills it has here and
nothing else: no skill is run. It goes online and counts towards your use.

Usage: prowess test [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
      --should <REQUEST>
          A request that should start it. Can be given several times

      --should-not <REQUEST>
          A request that should not start it. Can be given several times

      --from <FILE>
          A JSON file with requests, as `skill-creator` writes it: `[{"query": "…",
          "should_trigger": true}]`

      --times <TIMES>
          Ask each of them this often

          [default: 1]

  -y, --yes
          Do not ask before it is sent

  -g, --global
          Use your user account instead of the current project

Example:
  prowess test invoices --should "Check this invoice" --should-not "Write a poem"
```

## `prowess publish`

Publish a new version of the skills in this git repository.

```text
Checks every skill, writes what is new since the last version, and tags it. Nothing is
sent without --push.

Usage: prowess publish [OPTIONS] [VERSION]

Arguments:
  [VERSION]
          `patch`, `minor`, `major`, or a version such as 1.2.0

          [default: patch]

Options:
      --push
          Also send the tag to the remote

      --dry-run
          Only show what would be published

  -y, --yes
          Do not ask for confirmation
```

## `prowess pack`

Prepare a folder of skills for a website, so that others can install them from it.

```text
Usage: prowess pack --out <FOLDER> [FOLDER]

Arguments:
  [FOLDER]
          The folder with the skills

          [default: .]

Options:
  -o, --out <FOLDER>
          The root of the website
```

## `prowess mcp`

Let an agent search your sources and suggest skills, over MCP.

```text
Usage: prowess mcp

An agent starts this itself. For Claude Code:
  claude mcp add prowess -- prowess mcp

The agent cannot install, change or remove anything. What it suggests waits in
`prowess suggestions` until you accept or dismiss it.
```

## `prowess server list`

List the MCP servers of every agent, with signs of danger.

```text
Usage: prowess server list [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess server check`

Ask whether anybody still looks after your servers.

```text
Asks npm or PyPI about their packages and GitHub about the source, which tells them the
names. Packages that may come from a private index are left out. `list` and `doctor` then
show the answers without asking.

Usage: prowess server check [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess server search`

Search the official MCP registry by name.

```text
Usage: prowess server search [OPTIONS] <WORDS>...

Arguments:
  <WORDS>...


Options:
      --limit <LIMIT>
          Most results to show

          [default: 20]
```

## `prowess server show`

Show what a server in the registry needs.

```text
Usage: prowess server show <NAME>

Arguments:
  <NAME>
```

## `prowess server add`

Add a server to one or more agents.

```text
Usage: prowess server add [OPTIONS] <WHAT> [ADDRESS] [-- <COMMAND>...]

Arguments:
  <WHAT>
          A name from the registry, an https address, or your name for what follows

  [ADDRESS]
          The address behind that name

  [COMMAND]...
          The command that starts it

Options:
      --name <NAME>
          What to call it [default: from the registry or the address]

  -a, --agent <AGENT>
          Agents that get it [default: those chosen with `agents --set-default`, or found
          on this computer]

      --set <KEY=VALUE>
          An answer to something the server asks for, as in KEY=value; see `server show`

  -e, --env <KEY[=VALUE]>
          A variable for the command after `--`; just KEY to read it from the environment

      --header <NAME: VALUE>
          A header for an address, as in \"X-Key: ${MY_KEY}\"

      --sse
          The address uses the older protocol with server-sent events

      --option <NUMBER>
          Use the package with this place in `server show`, if there are several

          [default: 1]

      --allow-critical
          Go ahead despite critical security findings

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

Examples:
  prowess server add io.github.owner/server            from the registry
  prowess server add notes https://example.com/mcp     a website
  prowess server add notes -- npx -y notes-mcp@1.2.0   a program of your choice

Secrets stay out of the agents' files: they are read from environment variables,
unless you give them with --set, --env or --header.
```

## `prowess server try`

Start a server you have, and see whether it works and what it brings.

```text
Shows its tools and skills with signs of danger, and which skills have changed since the
last time. It uses none of them.

Usage: prowess server try [OPTIONS] <NAME>

Arguments:
  <NAME>


Options:
  -a, --agent <AGENT>
          The agent whose copy counts, if they differ

      --timeout <TIMEOUT>
          How long it may take, in seconds

          [default: 60]

  -y, --yes
          Do not ask before it is started

      --allow-critical
          Start it although it shows a critical sign of danger

  -g, --global
          Use your user account instead of the current project
```

## `prowess server share`

Give servers that one agent has to other agents.

```text
Usage: prowess server share [OPTIONS] --agent <AGENT> <NAMES>...

Arguments:
  <NAMES>...


Options:
  -a, --agent <AGENT>
          The agents that get it

      --from <AGENT>
          The agent whose copy counts, if they differ

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback

      --allow-critical
          Go ahead despite critical security findings
```

## `prowess server remove`

Remove servers from the agents that have it.

```text
Usage: prowess server remove [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
  -a, --agent <AGENT>
          Only from these agents

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess server disable`

Turn servers off without removing them, for agents that have a setting for that.

```text
Usage: prowess server disable [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
  -a, --agent <AGENT>
          Only for these agents

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess server enable`

Turn servers on again.

```text
Usage: prowess server enable [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
  -a, --agent <AGENT>
          Only for these agents

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess server protect`

Move the keys of servers out of the agents' files into the system's safe.

```text
The agent then starts Prowess, which gets the keys from the safe and starts the server
with them. For servers that run on this computer.

Usage: prowess server protect [OPTIONS] <NAMES>...

Arguments:
  <NAMES>...


Options:
  -a, --agent <AGENT>
          Only for these agents

      --back
          Write the keys into the files again

  -g, --global
          Use your user account instead of the current project

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop

      --force
          Replace edited or unmanaged copies, keeping a backup for rollback
```

## `prowess server keys`

List what Prowess has put into the system's safe, without the keys.

```text
Usage: prowess server keys [OPTIONS]

Options:
      --forget <PLACE>
          Delete these from the safe, by the name that this command shows

  -y, --yes
          Do not ask
```

## `prowess server history`

List the changes to servers that can be undone.

```text
Usage: prowess server history [OPTIONS]

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess server undo`

Undo a change to a server.

```text
Usage: prowess server undo [OPTIONS] [ID]

Arguments:
  [ID]
          Number from `server history`; the latest change if omitted

Options:
  -g, --global
          Use your user account instead of the current project
```

## `prowess plugin new`

Make a plugin from skills and MCP servers that are installed here.

```text
Writes a new folder that Claude Code can install, and agents that read the shared format
of agent-plugins.org. Keys are left out.

Usage: prowess plugin new [OPTIONS] --description <DESCRIPTION> <NAME>

Arguments:
  <NAME>


Options:
  -d, --description <DESCRIPTION>
          What it is for

      --skill <SKILL>


      --server <SERVER>


      --author <AUTHOR>
          Your name, or that of your organisation

      --license <LICENSE>
          Such as MIT

  -o, --out <OUT>
          Where the new folder goes

          [default: .]

  -g, --global
          Use your user account instead of the current project

Example:
  prowess plugin new writing --description "How we write" --skill docs,tone --server
  notion
```

## `prowess plugin list`

List the plugins of every agent, and what is in them.

```text
Usage: prowess plugin list [OPTIONS]

Options:
  -a, --agent <AGENT>
          Only of these agents
```

## `prowess plugin search`

Search the plugins that can be installed.

```text
Usage: prowess plugin search [OPTIONS] [WORDS]...

Arguments:
  [WORDS]...


Options:
  -a, --agent <AGENT>
          Only for these agents [default: those found on this computer]

      --limit <LIMIT>
          [default: 20]
```

## `prowess plugin show`

Show what is in an installed plugin, and its danger signs.

```text
Usage: prowess plugin show [OPTIONS] <ID>

Arguments:
  <ID>
          As in `plugin list`

Options:
  -a, --agent <AGENT>
          Whose, if several agents have it
```

## `prowess plugin install`

Look into a plugin, then let the agent install it.

```text
Usage: prowess plugin install [OPTIONS] <ID>

Arguments:
  <ID>
          A name from `plugin search`, as in name@marketplace

Options:
  -a, --agent <AGENT>
          The agent that gets it, if there are several with this name

      --scope <SCOPE>
          For all your projects, for everybody in this one, or only for you in this one

          [default: user]
          [possible values: user, project, local]

      --allow-critical
          Go ahead despite critical security findings

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop
```

## `prowess plugin enable`

Turn plugins on.

```text
Usage: prowess plugin enable [OPTIONS] <IDS>...

Arguments:
  <IDS>...
          As in `plugin list`

Options:
  -a, --agent <AGENT>
          Whose, if several agents have it

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop
```

## `prowess plugin disable`

Turn plugins off without removing them.

```text
Usage: prowess plugin disable [OPTIONS] <IDS>...

Arguments:
  <IDS>...
          As in `plugin list`

Options:
  -a, --agent <AGENT>
          Whose, if several agents have it

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop
```

## `prowess plugin remove`

Let the agent remove plugins.

```text
Usage: prowess plugin remove [OPTIONS] <IDS>...

Arguments:
  <IDS>...
          As in `plugin list`

Options:
  -a, --agent <AGENT>
          Whose, if several agents have it

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop
```

## `prowess plugin update`

Let the agent update plugins.

```text
Usage: prowess plugin update [OPTIONS] <IDS>...

Arguments:
  <IDS>...
          As in `plugin list`

Options:
  -a, --agent <AGENT>
          Whose, if several agents have it

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop
```

## `prowess suggestions`

List the skills that agents suggested, and accept or dismiss them.

```text
Usage: prowess suggestions [COMMAND]

Commands:
  accept   Install what was suggested, after showing the plan
  dismiss  Delete a suggestion
  help     Print this message or the help of the given subcommand(s)
```

## `prowess suggestions accept`

Install what was suggested, after showing the plan.

```text
Usage: prowess suggestions accept [OPTIONS] <ID>

Arguments:
  <ID>


Options:
  -a, --agent <AGENT>
          Agents to install for

  -y, --yes
          Do not ask for confirmation

      --dry-run
          Show what would happen and stop
```

## `prowess suggestions dismiss`

Delete a suggestion.

```text
Usage: prowess suggestions dismiss <ID>

Arguments:
  <ID>
```

## `prowess completions`

Print a completion script for your shell.

```text
Usage: prowess completions <SHELL>

Arguments:
  <SHELL>
          [possible values: bash, elvish, fish, powershell, zsh]
```
