# Write, test and publish a skill

A skill is a folder with a `SKILL.md`. Its head says what the skill does and when to use it, and the rest is what the agent should do. The format is the open [Agent Skills specification](https://agentskills.io/specification).

## Start

In the app, *New skill* on the page Discover skills. In a terminal:

```sh
prowess create release-notes --description "Writes release notes from the commits since the last tag. Use it when a release is being prepared."
prowess install ./release-notes --agent claude
```

The agent reads only the name and the description until it needs the skill, so they decide whether it is ever used. Say what it does, and when.

## Write

*Edit* at a skill of your own opens it in the app. While you type, it says what is wrong, which danger signs somebody who installs it will see, and about how many tokens the skill adds to every conversation. Your own editor works as well:

```sh
prowess validate release-notes
prowess update release-notes
```

`update` brings the new text to the agents, if you installed the skill from its folder.

## Test

Does it start when it should? Ask with requests as you would write them:

```sh
prowess test release-notes \
  --should "Prepare the release notes for 2.0" \
  --should-not "Write a commit message"
```

This asks Claude Code, with the names and descriptions of the skills you have there and nothing else. No skill is run. It counts towards your use, so Prowess asks first. A model does not always do the same: `--times 3` asks more often. If another skill starts instead, the two descriptions are too much alike; `prowess doctor` finds such pairs.

It tells you that the skill starts, not that it does its work well. For that, use it.

## Publish

Put your skills into a git repository, each in a folder of its own, and commit. Then:

```sh
prowess publish minor --push
```

Every skill is checked, and one that does not follow the specification or has a critical danger sign stops it. The titles of your commits become the notes for each skill that has changed. Without `--push`, the version stays on your computer. Others get it with:

```sh
prowess install owner/repository --all
prowess install owner/repository@^1.2 --all
```

To offer skills from a website instead, `prowess pack` prepares the files.

## Make a plugin

A plugin brings several skills and MCP servers at once:

```sh
prowess plugin new writing --description "How we write" --skill tone,docx --server notion
```

Claude Code, Codex and GitHub Copilot install it from a repository of your own. It follows the shared format of [agent-plugins.org](https://agent-plugins.org/specification). Keys are left out, and Prowess names what each person has to set.
