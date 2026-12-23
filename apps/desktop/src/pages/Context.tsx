// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useMemo, useState } from "react";
import { api, count } from "../api";
import type { CostView, Overview, PartView } from "../bindings";
import { Glyph } from "../parts/Glyph";
import { AgentIcon } from "../parts/Icon";
import type { Chosen } from "../usePluginPlan";

interface Props {
  overview: Overview;
  /** Counts how often everything was read. */
  reads: number;
  show: (skill: string) => void;
  showServer: (server: string) => void;
  showPlugin: (plugin: Chosen) => void;
}

const WINDOW = 200_000;
const KINDS: Record<string, string> = { skill: "Skill", server: "MCP server", plugin: "Plugin" };
const number = (n: number) => n.toLocaleString("en");

/** What agents read before anyone has asked them something. */
export function Context({ overview, reads, show, showServer, showPlugin }: Props) {
  const [costs, setCosts] = useState<CostView[]>();
  const [failed, setFailed] = useState<string>();
  const [chosen, setChosen] = useState<string>();
  const found = useMemo(() => overview.agents.filter((agent) => agent.found), [overview.agents]);
  const ids = found.map((agent) => agent.id).join();
  useEffect(() => {
    let current = true;
    api.costs(ids ? ids.split(",") : []).then(
      (next) => {
        if (!current) return;
        setCosts(next);
        setFailed(undefined);
      },
      (error) => current && setFailed(String(error)),
    );
    return () => {
      current = false;
    };
  }, [ids, reads]);

  const nameOf = (id: string) => found.find((agent) => agent.id === id)?.name ?? id;
  const cost = costs?.find((one) => one.agent === chosen) ?? costs?.[0];
  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Context</h1>
          <p className="soft">
            Every conversation starts with a list of what the agent has. The longer it is, the less room there is for
            your work, and the harder it is for the agent to choose.
          </p>
        </div>
      </div>
      {failed && <p className="hint bad">This could not be counted. {failed}</p>}
      {!costs && !failed && <p className="nothing">Counting what your agents read…</p>}
      {costs?.length === 0 && <p className="nothing">No agent was found on this computer.</p>}
      {costs && costs.length > 0 && (
        <div className="budgets" role="group" aria-label="Agent">
          {costs.map((one) => (
            <button key={one.agent} aria-pressed={one === cost} onClick={() => setChosen(one.agent)}>
              <AgentIcon id={one.agent} size={20} />
              <span>{nameOf(one.agent)}</span>
              <small>
                {one.atMost ? "at most" : "about"} {number(one.start)} tokens
              </small>
            </button>
          ))}
        </div>
      )}
      {cost && <Parts key={cost.agent} of={cost} name={nameOf(cost.agent)} {...{ show, showServer, showPlugin }} />}
    </div>
  );
}

type Opening = Pick<Props, "show" | "showServer" | "showPlugin">;

function Parts({ of: cost, name, ...opening }: { of: CostView; name: string } & Opening) {
  const { parts, skillList, skillLimit } = cost;
  if (parts.length === 0) return <p className="nothing">{name} has no skills, servers or plugins here.</p>;
  const known = parts.filter((part) => part.start !== null);
  const unknown = parts.filter((part) => part.start === null);
  const largest = Math.max(1, ...known.map((part) => part.start!));
  const inside = parts.reduce((sum, part) => sum + part.servers, 0);
  const tooLong = skillLimit !== null && skillList > skillLimit;
  return (
    <>
      {tooLong && (
        <p className="hint bad">
          <b>Too many skills.</b> Their list has about {number(skillList)} tokens. In a window of {number(WINDOW)} it may
          have {number(skillLimit)}, so {name} leaves some of it out and can overlook a skill that fits. Turn off or
          remove what you do not need, the largest first.
        </p>
      )}
      {known.length > 0 && (
        <table className="cost-table" aria-label={`What ${name} reads`}>
          <thead>
            <tr>
              <th scope="col">Name</th>
              <th scope="col" aria-label="Compared" />
              <th scope="col">At the start</th>
              <th scope="col" title="If the agent reads the instructions or tools completely">
                All of it
              </th>
            </tr>
          </thead>
          <tbody>
            {known.map((part) => (
              <tr key={part.kind + (part.id ?? part.name) + part.here}>
                <td>
                  <Named part={part} agent={cost.agent} {...opening} />
                </td>
                <td>{part.start! > 0 && <i className="meter" style={{ width: `${(part.start! / largest) * 100}%` }} />}</td>
                <td>{number(part.start!)}</td>
                <td>{part.whole !== null && number(part.whole)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {unknown.length > 0 && (
        <>
          <h2>Not counted yet</h2>
          <table className="cost-table" aria-label="Not counted yet">
            <tbody>
              {unknown.map((part) => (
                <tr key={part.kind + (part.id ?? part.name) + part.here}>
                  <td>
                    <Named part={part} agent={cost.agent} {...opening} />
                  </td>
                  <td>
                    {part.kind === "server" && part.here && (
                      <button aria-label={`Test ${part.name}`} onClick={() => opening.showServer(part.name)}>
                        Test it
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="soft footnote">Only the server itself knows its tools. After a test, they are counted here.</p>
        </>
      )}
      <p className="soft footnote">
        Tokens are estimated, with 4 characters each.
        {cost.atMost && !tooLong && ` ${name} does not say exactly how it lists these, so it can be less.`}
        {inside > 0 && ` ${count(inside, "server")} inside plugins ${inside === 1 ? "is" : "are"} not counted.`} The
        agent’s own instructions and files such as CLAUDE.md are not counted either.
      </p>
    </>
  );
}

function Named({ part, agent, show, showServer, showPlugin }: { part: PartView; agent: string } & Opening) {
  const { kind, name, id, here, tools, inside } = part;
  const open = () => {
    if (kind === "plugin") showPlugin({ agent, id: id ?? name });
    else (kind === "server" ? showServer : show)(name);
  };
  const about = [
    KINDS[kind],
    tools !== null && count(tools, "tool"),
    inside > 0 && count(inside, "part"),
    !here && "in your account",
  ];
  return (
    <div className="cost-name">
      <Glyph name={name} />
      <div>
        {here ? <button onClick={open}>{name}</button> : <b>{name}</b>}
        <small>{about.filter(Boolean).join(", ")}</small>
      </div>
    </div>
  );
}
