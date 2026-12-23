import { Copy01Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, type Run } from "../api";
import { Code } from "./Code";
import { Icon } from "./Icon";

const waysFor = (command: string) => [
  {
    name: "Claude Code",
    how: "Run this in a terminal.",
    text: `claude mcp add prowess -- ${command.includes(" ") ? `"${command}"` : command} mcp`,
  },
  {
    name: "Other agents",
    how: "Many read this from their MCP settings.",
    text: `{ "mcpServers": { "prowess": { "command": ${JSON.stringify(command)}, "args": ["mcp"] } } }`,
  },
];

/** How an agent can be allowed to suggest skills. */
export function Connect({ run }: { run: Run }) {
  /** Nothing if the command line is not on this computer. */
  const [command, setCommand] = useState<string | null>("prowess");
  useEffect(() => {
    // Without an answer, the usual name is as good as any.
    api.appInfo().then((info) => setCommand(info.command), () => undefined);
  }, []);
  const copy = (text: string) =>
    void run("Copying", async () => {
      await navigator.clipboard.writeText(text);
      return "Copied.";
    });
  return (
    <section className="connect">
      <h2>Let agents suggest skills</h2>
      <p className="soft">
        A connected agent can search your sources and ask for a skill. It cannot install anything: you see each request
        here and decide.
        {command === null && (
          <>
            {" "}
            This needs the <code>prowess</code> command line, which was not found on this computer.
          </>
        )}
      </p>
      <ul>
        {waysFor(command ?? "prowess").map(({ name, how, text }) => (
          <li key={name}>
            <div>
              <b>{name}</b>
              <small className="soft">{how}</small>
            </div>
            <code>
              <Code text={text} language={text.startsWith("{") ? "json" : "bash"} />
            </code>
            <button className="square" aria-label={`Copy for ${name}`} title="Copy" onClick={() => copy(text)}>
              <Icon of={Copy01Icon} size={16} />
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
