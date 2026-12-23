// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ArrowRight01Icon, PlusSignIcon } from "@hugeicons/core-free-icons";
import { Fragment, useId, useState } from "react";
import { api, count, takesSkills, type Ask, type Run } from "../api";
import type { AgentRow, Overview, Plugins, Servers } from "../bindings";
import { Connect } from "../parts/Connect";
import { NO_SKILLS, Unknown, pluginsOf } from "../parts/PluginCount";
import { AgentIcon, Icon } from "../parts/Icon";
import { OwnAgentForm } from "../parts/OwnAgentForm";
import { Successor } from "../parts/Successor";

interface Props {
  overview: Overview;
  servers?: Servers;
  plugins?: Plugins;
  busy: boolean;
  run: Run;
  ask: Ask;
  choose: (ids: string[]) => void;
  showSkills: (id: string) => void;
  /** Reads everything again. */
  changed: () => Promise<void>;
}

export function Agents({ overview, servers, plugins, busy, run, ask, choose, showSkills, changed }: Props) {
  const [open, setOpen] = useState<string>();
  const [adding, setAdding] = useState(false);
  const change = (label: string, work: () => Promise<void>, done: string) =>
    void run(label, async () => {
      await work();
      await changed();
      return done;
    });
  const { agents, skills, defaultAgents } = overview;
  // One that gets new things belongs to the others, found or not.
  const inUse = ({ id, found }: AgentRow) => found || defaultAgents.includes(id);
  const used = agents.filter(inUse);
  const rest = agents.filter((agent) => !inUse(agent));
  const found = agents.filter((agent) => agent.found);
  const all = found.length === defaultAgents.length && found.every(({ id }) => defaultAgents.includes(id));

  const table = (rows: AgentRow[], label: string) => (
    <table className="who agents" aria-label={label}>
      <thead>
        <tr>
          <th scope="col">Agent</th>
          <th scope="col">Skills</th>
          <th scope="col">MCP servers</th>
          <th scope="col">Plugins</th>
          <th scope="col">New installs</th>
        </tr>
      </thead>
      <tbody>
        {rows.map((agent) => (
          <Row
            key={agent.id}
            agent={agent}
            sizes={[
              takesSkills(agent) ? skills.filter((skill) => skill.visibleTo.includes(agent.id)).length : null,
              servers?.servers.filter((server) => server.copies.some((copy) => copy.agent === agent.id)).length,
              plugins && pluginsOf(plugins, agent.id),
            ]}
            open={open === agent.id}
            toggle={() => setOpen(open === agent.id ? undefined : agent.id)}
            on={defaultAgents.includes(agent.id)}
            fixed={busy || (defaultAgents.length === 1 && defaultAgents[0] === agent.id)}
            set={(on) => choose(on ? [...defaultAgents, agent.id] : defaultAgents.filter((id) => id !== agent.id))}
            showSkills={() => showSkills(agent.id)}
            forget={() =>
              change(`Removing ${agent.name}`, () => api.removeOwnAgent(agent.id), `Prowess no longer looks after ${agent.name}. Its files are as they were.`)
            }
          />
        ))}
      </tbody>
    </table>
  );

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Agents</h1>
          <p className="soft">{count(found.length, "agent")} found on this computer</p>
        </div>
        <div className="head-tools">
          {found.length > 0 && !all && (
            <button disabled={busy} onClick={() => choose([])}>
              Turn on all found
            </button>
          )}
          <button disabled={busy} onClick={() => setAdding(true)}>
            <Icon of={PlusSignIcon} size={16} />
            Add an agent
          </button>
        </div>
      </div>
      {adding && (
        <OwnAgentForm
          close={() => setAdding(false)}
          add={(agent) => {
            setAdding(false);
            change(`Adding ${agent.name}`, () => api.addOwnAgent(agent), `Added ${agent.name}. New installs go to it as well.`);
          }}
        />
      )}
      <Successor {...{ overview, servers, busy, ask }} />
      {used.length > 0 ? table(used, "Your agents") : <p className="soft">No agent was found on this computer.</p>}
      {rest.length > 0 && (
        <details className="more-agents">
          <summary>
            <Icon of={ArrowRight01Icon} size={15} />
            <span>{count(rest.length, "more agent")} supported, not found here</span>
            <span className="more-icons" aria-hidden="true">
              {rest.map(({ id }) => (
                <AgentIcon key={id} id={id} size={16} />
              ))}
            </span>
          </summary>
          {table(rest, "Agents that were not found")}
        </details>
      )}
      <Connect run={run} />
    </div>
  );
}

interface RowProps {
  agent: AgentRow;
  /** Skills, MCP servers and plugins. Not known until they were read. */
  sizes: (number | null | undefined)[];
  open: boolean;
  toggle: () => void;
  on: boolean;
  /** The last one cannot be turned off. */
  fixed: boolean;
  set: (on: boolean) => void;
  showSkills: () => void;
  forget: () => void;
}

/** The numbers of one agent. Where its files are is shown on request. */
function Row({ agent, sizes, open, toggle, on, fixed, set, showSkills, forget }: RowProps) {
  const { id, name, tested, own, program, settings, folders } = agent;
  const more = useId();
  return (
    <Fragment>
      <tr data-open={open || undefined}>
        <th scope="row">
          <button className="agent-name" aria-expanded={open} aria-controls={open ? more : undefined} onClick={toggle}>
            <Icon of={ArrowRight01Icon} size={15} />
            <AgentIcon id={id} size={20} />
            {name}
          </button>
        </th>
        {sizes.map((size, at) => (
          <td key={at} data-none={!size || undefined}>
            {size === null ? <Unknown why={at === 0 ? NO_SKILLS : undefined} /> : size?.toLocaleString()}
          </td>
        ))}
        <td>
          <label className="switch">
            <input
              type="checkbox"
              role="switch"
              aria-label={`Install for ${name} by default`}
              title={fixed && on ? "At least one agent has to get new installs" : undefined}
              disabled={fixed}
              checked={on}
              onChange={() => set(!on)}
            />
          </label>
        </td>
      </tr>
      {open && (
        <tr className="agent-more" id={more}>
          <td colSpan={5}>
            <dl>
              <dt>Skill folders</dt>
              <dd>
                {folders.length === 0 && NO_SKILLS}
                {folders.map((folder) => (
                  <code key={folder}>{folder}</code>
                ))}
              </dd>
              {settings && (
                <>
                  <dt>Settings</dt>
                  <dd>
                    <code>{settings}</code>
                  </dd>
                </>
              )}
              {program && (
                <>
                  <dt>Program</dt>
                  <dd>
                    <code>{program}</code>
                  </dd>
                </>
              )}
              <dt>Support</dt>
              <dd>{own ? "Added by you" : tested ? "Tested with the real program" : "Based on its documentation"}</dd>
            </dl>
            {!!sizes[0] && <button onClick={showSkills}>Show its skills</button>}
            {own && <button onClick={forget}>Remove from Prowess</button>}
          </td>
        </tr>
      )}
    </Fragment>
  );
}
