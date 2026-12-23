// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { AgentRow, Companion } from "../bindings";
import { AgentIcon } from "./Icon";

interface Props {
  of: Companion[];
  what: "server" | "skill";
  agents: AgentRow[];
  chosen: ReadonlySet<string>;
  /** Absent when there is nothing to choose. */
  choose?: (names: ReadonlySet<string>) => void;
}

/** Servers that go with skills, or skills that go with a server. */
export function Together({ of, what, agents, chosen, choose }: Props) {
  if (of.length === 0) return null;
  const toggle = (name: string) => {
    const next = new Set(chosen);
    if (!next.delete(name)) next.add(name);
    choose?.(next);
  };
  const thing = what === "server" ? "MCP server" : "skill";
  return (
    <section className="together">
      <h3>{choose ? `Also remove the ${thing} that goes with it` : "These MCP servers come back too"}</h3>
      <ul>
        {of.map(({ name, why, agents: holders }) => (
          <li key={name}>
            <label>
              {choose && (
                <input type="checkbox" aria-label={`Also remove ${name}`} checked={chosen.has(name)} onChange={() => toggle(name)} />
              )}
              <span>
                <b>{name}</b>
                <small>{why}.</small>
              </span>
              {holders.map((id) => (
                <span key={id} title={agents.find((agent) => agent.id === id)?.name ?? id}>
                  <AgentIcon id={id} size={16} />
                </span>
              ))}
            </label>
          </li>
        ))}
      </ul>
    </section>
  );
}

export const suggested = (of: Companion[]) => new Set(of.filter((one) => one.chosen).map((one) => one.name));
