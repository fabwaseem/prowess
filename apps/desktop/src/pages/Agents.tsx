import { Folder01Icon } from "@hugeicons/core-free-icons";
import { count, type Run } from "../api";
import type { AgentRow, Overview, Plugins, Servers } from "../bindings";
import { Connect } from "../parts/Connect";
import { AgentIcon, Icon } from "../parts/Icon";

interface Props {
  overview: Overview;
  servers?: Servers;
  plugins?: Plugins;
  busy: boolean;
  run: Run;
  choose: (ids: string[]) => void;
}

export function Agents({ overview, servers, plugins, busy, run, choose }: Props) {
  const found = overview.agents.filter((agent) => agent.found);
  const others = overview.agents.filter((agent) => !agent.found);
  const { defaultAgents } = overview;

  const list = (agents: AgentRow[]) => (
    <ul className="agents">
      {agents.map((agent) => {
        const skills = overview.skills.filter((skill) => skill.visibleTo.includes(agent.id)).length;
        const others = [
          count(servers?.servers.filter((server) => server.copies.some((copy) => copy.agent === agent.id)).length ?? 0, "MCP server"),
          count(plugins?.plugins.filter((plugin) => plugin.agent === agent.id).length ?? 0, "plugin"),
        ];
        const byDefault = defaultAgents.includes(agent.id);
        return (
          <li key={agent.id} data-found={agent.found || undefined}>
            <span className="agent-badge">
              <AgentIcon id={agent.id} size={26} />
            </span>
            <div className="agent-text">
              <h3>{agent.name}</h3>
              <small>{agent.tested ? "Tested with the real program" : "Support is based on its documentation"}</small>
            </div>
            <span className="agent-count">
              {[count(skills, "skill"), ...others].map((text) => (
                <span key={text}>{text}</span>
              ))}
            </span>
            <div className="agent-folders">
              {agent.folders.map((folder) => (
                <span key={folder}>
                  <Icon of={Folder01Icon} size={14} />
                  <code>{folder}</code>
                </span>
              ))}
            </div>
            <label className="switch">
              <input
                type="checkbox"
                role="switch"
                aria-label={`Install for ${agent.name} by default`}
                disabled={busy || (byDefault && defaultAgents.length === 1)}
                checked={byDefault}
                onChange={() =>
                  choose(byDefault ? defaultAgents.filter((id) => id !== agent.id) : [...defaultAgents, agent.id])
                }
              />
              By default
            </label>
          </li>
        );
      })}
    </ul>
  );

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Agents</h1>
          <p className="soft">
            {count(found.length, "agent")} found on this computer. New skills and MCP servers go to the ones switched on.
          </p>
        </div>
        <button disabled={busy} onClick={() => choose([])}>
          Use all that are found
        </button>
      </div>
      {list(found)}
      <Connect run={run} />
      {others.length > 0 && (
        <>
          <h2>Not found here</h2>
          {list(others)}
        </>
      )}
    </div>
  );
}
