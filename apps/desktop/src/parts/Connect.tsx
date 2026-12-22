import { Copy01Icon } from "@hugeicons/core-free-icons";
import type { Run } from "../api";
import { Code } from "./Code";
import { Icon } from "./Icon";

const COMMAND = "claude mcp add prowess -- prowess mcp";
const SETTINGS = '{ "mcpServers": { "prowess": { "command": "prowess", "args": ["mcp"] } } }';

const WAYS = [
  { name: "Claude Code", how: "Run this in a terminal.", text: COMMAND },
  { name: "Other agents", how: "Many read this from their MCP settings.", text: SETTINGS },
];

/** How an agent can be allowed to suggest skills. */
export function Connect({ run }: { run: Run }) {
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
        here and decide. This needs the <code>prowess</code> command line.
      </p>
      <ul>
        {WAYS.map(({ name, how, text }) => (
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
