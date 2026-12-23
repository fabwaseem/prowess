// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon } from "@hugeicons/core-free-icons";
import type { KeyboardEvent, MouseEvent } from "react";
import { count, isSerious } from "../api";
import type { AgentRow, ServerRow } from "../bindings";
import type { AskServer as Ask } from "../useServerPlan";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";
import { Marks } from "./Labels";
import type { useChoice } from "../useChoice";

export type Choice = ReturnType<typeof useChoice>;

interface Props {
  servers: ServerRow[];
  agents: AgentRow[];
  /** Agents that can have servers here, by id. */
  able: ReadonlySet<string>;
  selected?: string;
  busy: boolean;
  ask: Ask;
  show: (server: string) => void;
  choice: Choice;
}

/** Which agent has which server, in the way the skills are listed. */
export function ServerList({ servers, agents, able, selected, busy, ask, show, choice }: Props) {
  const keys = (event: KeyboardEvent) => {
    const at = servers.findIndex((server) => server.name === selected);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: servers.length - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    const next = servers[Math.min(servers.length - 1, Math.max(0, to))]!;
    show(next.name);
    document.getElementById(`server-${next.name}`)?.scrollIntoView({ block: "nearest" });
  };
  return (
    <div className="reach servers" tabIndex={0} aria-label="Servers" data-choosing={choice.chosen.size > 0 || undefined} onKeyDown={keys}>
      <div
        className="reach-table"
        role="table"
        aria-label="Which agent has which server"
        style={{ "--agents": agents.length } as React.CSSProperties}
      >
        <div className="reach-head" role="row">
          <span role="columnheader">
            <input type="checkbox" aria-label="Choose all that are shown" checked={choice.allChosen} onChange={choice.chooseAll} />
          </span>
          <span role="columnheader" className="by-name">
            Name
          </span>
          {agents.map((agent) => (
            <span role="columnheader" className="by-agent" key={agent.id} title={agent.name}>
              <AgentIcon id={agent.id} size={16} />
              <span className="unseen">{agent.name}</span>
            </span>
          ))}
        </div>
        <div role="rowgroup">
          {servers.map((server) => (
            <Row key={server.name} server={server} here={server.name === selected} {...{ agents, able, busy, ask, choice }} />
          ))}
        </div>
      </div>
    </div>
  );
}

type RowProps = Omit<Props, "servers" | "selected" | "show"> & { server: ServerRow; here: boolean };

function Row({ server, here, agents, able, busy, ask, choice }: RowProps) {
  const { name, copies } = server;
  const source = copies.find((copy) => copy.understood);
  const serious = copies.flatMap((copy) => copy.findings).filter(isSerious).length;
  const still = (event: MouseEvent) => event.stopPropagation();
  return (
    <div id={`server-${name}`} className="reach-row" role="row" data-selected={here || undefined} data-chosen={choice.chosen.has(name) || undefined} onClick={(event) => choice.pick(name, event)}>
      <span role="cell" className="choose">
        <input type="checkbox" aria-label={`Choose ${name}`} checked={choice.chosen.has(name)} onClick={still} onChange={() => choice.toggle(name)} />
      </span>
      <div role="rowheader" className="skill">
        <Glyph name={name} size={28} />
        <div>
          <p className="skill-line">
            <button className="name" title={name} aria-expanded={here}>
              {name}
            </button>
            <Marks thing={{ kind: "server", name, agent: null }} />
            {server.differs && <span className="tag warn">Not the same everywhere</span>}
            {copies.some((copy) => copy.neglected) && (
              <span
                className={copies.some((copy) => copy.neglected?.dangerous) ? "tag bad" : "tag warn"}
                title={(copies.find((copy) => copy.neglected?.dangerous) ?? copies.find((copy) => copy.neglected))!.neglected!.problem}
              >
                {copies.some((copy) => copy.neglected?.dangerous) ? "Reported as harmful" : "No longer maintained"}
              </span>
            )}
            {serious > 0 && (
              <span className="tag bad" title={count(serious, "serious danger sign")}>
                <Icon of={Alert02Icon} size={12} />
                {serious}
              </span>
            )}
          </p>
          <small className="mono">{copies[0]!.what}</small>
        </div>
      </div>
      {agents.map((agent) => {
        const mine = copies.filter((copy) => copy.agent === agent.id);
        if (mine.length === 0 && source && able.has(agent.id)) {
          return (
            <span role="cell" key={agent.id} className="spot">
              <button
                disabled={busy}
                aria-label={`Give ${name} to ${agent.name}`}
                title={`Give it to ${agent.name}`}
                onClick={(event) => {
                  still(event);
                  ask({ kind: "share", name, from: source.agent, agents: [agent.id] });
                }}
              />
            </span>
          );
        }
        const on = mine.some((copy) => copy.enabled);
        const words = on ? `${agent.name} uses it` : mine.length > 0 ? `Turned off in ${agent.name}` : `${agent.name} does not have it`;
        return (
          <span role="cell" key={agent.id} className={on ? "spot lit" : mine.length > 0 ? "spot off" : "spot"} title={words}>
            <i role="img" aria-label={words} />
          </span>
        );
      })}
    </div>
  );
}
