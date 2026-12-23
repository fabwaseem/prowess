# Links that open Prowess

A website or a README can link to a skill, an MCP server or a plugin, so that somebody who has the desktop app sees it there.

| For | Link |
|---|---|
| A skill on GitHub | `prowess://skill/<owner>/<repository>/<skill>` |
| A server from the [MCP registry](https://registry.modelcontextprotocol.io) | `prowess://server/<publisher>/<name>`, such as `prowess://server/io.github.github/github-mcp-server` |
| A plugin | `prowess://plugin/<name>` |

Prowess first asks whether you want to look at it. Only then it reads the source. Nothing is installed by a link: after the look, everything goes the usual way, with the findings, a plan and your yes. A link can hold nothing but these names, and one that holds anything else is ignored.

GitHub does not make such links clickable in a README. Put the command beside it, which works everywhere:

```sh
prowess install <owner>/<repository>/<skill>
```

The links work once the desktop app is installed with its installer, on Windows, macOS and Linux. They were tried on Windows.
