// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Copy01Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, type Run } from "../api";
import { Code } from "./Code";
import { Icon } from "./Icon";

const waysFor = (command: string) => [
  {
    name: "Claude Code",
    how: "Run this in a terminal.",
    language: "bash",
    text: `claude mcp add prowess -- ${command.includes(" ") ? `"${command}"` : command} mcp`,
  },
  {
    name: "Other agents",
    how: "Add this to the agent's MCP settings.",
    language: "json",
    text: JSON.stringify({ mcpServers: { prowess: { command, args: ["mcp"] } } }, null, 2),
  },
];

/** How an agent can be allowed to suggest something. */
export function Connect({ run }: { run: Run }) {
  /** Nothing if the command line is not on this computer. */
  const [command, setCommand] = useState<string | null>("prowess");
  const [chosen, choose] = useState(0);
  useEffect(() => {
    // Without an answer, the usual name is as good as any.
    api.appInfo().then((info) => setCommand(info.command), () => undefined);
  }, []);
  const copy = (text: string) =>
    void run("Copying", async () => {
      await navigator.clipboard.writeText(text);
      return "Copied.";
    });
  const ways = waysFor(command ?? "prowess");
  const way = ways[chosen]!;
  return (
    <section className="connect" aria-labelledby="connect">
      <div>
        <h2 id="connect">Let agents make suggestions</h2>
        <p className="soft">
          A connected agent can look for skills, MCP servers and plugins, and ask for one. It cannot install anything: each request comes
          to Home, where you decide.
        </p>
        {command === null && (
          <p className="soft">
            This needs the <code>prowess</code> command line, which was not found on this computer.
          </p>
        )}
      </div>
      <div className="connect-how">
        <div>
          <div className="segments" role="group" aria-label="Connect">
            {ways.map(({ name }, at) => (
              <button key={name} aria-pressed={at === chosen} onClick={() => choose(at)}>
                {name}
              </button>
            ))}
          </div>
          <small>{way.how}</small>
          <button aria-label={`Copy for ${way.name}`} onClick={() => copy(way.text)}>
            <Icon of={Copy01Icon} size={15} />
            Copy
          </button>
        </div>
        <pre tabIndex={0}>
          <Code text={way.text} language={way.language} />
        </pre>
      </div>
    </section>
  );
}
