# First steps

Prowess manages the skills, MCP servers and plugins of your AI agents. The desktop app and the command line do the same things; install the app and you have both.

## What is here already

The app opens with what your agents have, what stands out, and what to do next. In a terminal:

```sh
prowess start
```

Nothing is changed. What another tool installed shows up by itself. `prowess list`, `prowess server list` and `prowess plugin list` show each kind.

## Find something

Under *Discover* in the app, or in a terminal:

```sh
prowess discover postgres
prowess recommend
```

The second one looks at which packages your project uses, and for what has their names. Many installs mean that something is popular, not that it is safe.

## Install it

```sh
prowess install anthropics/skills/internal-comms --agent claude,codex
prowess server add io.github.owner/server --agent claude,codex
prowess plugin install code-review@claude-plugins-official
```

You see a plan first: which files are written, for whom, and which danger signs were found. Nothing happens before your yes. Add `--global` for all your projects.

A skill tells your agent what to do, and a server or plugin can do whatever you can. Read what a stranger wrote before you agree. What Prowess checks, and what no check can tell, is in [Security](../SECURITY.md).

## When it does not work

```sh
prowess doctor
prowess server try notes
```

`doctor`, or the page Health, says which copy of a skill each agent uses and what is in the way. `server try` starts a server after your yes and says what it can do, or why it fails.

## Go back

```sh
prowess rollback
prowess server undo
```

The first undoes the last change to skills, the second the last one to servers. The page History has both. What an agent did itself, such as installing a plugin, is undone with the agent.

## For a whole team

```sh
prowess init
prowess install
```

`init` writes `prowess.toml` with what the project needs, `install` brings it, for each person and their agents. Commit that file and `prowess.lock`. If the project has an `apm.yml` or a `skills-lock.json`, `prowess init --import` starts from it. See [Project file and policies](PROJECT-FILE.md).

To give somebody a few things without a project, put them in a set and share it:

```sh
prowess set create Writing --skills tone,docx --servers notion --global
prowess set share Writing writing.tar.gz --global
prowess setup load writing.tar.gz
```

The last line is for the other person. No keys are in the file.
