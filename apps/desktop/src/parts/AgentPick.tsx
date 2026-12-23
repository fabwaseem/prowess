// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { ReactNode } from "react";
import { AgentDrop, FEW } from "./AgentDrop";
import { AgentIcon } from "./Icon";

interface Props {
  agents: { id: string; name: string; size: number }[];
  /** All of them if there is none. */
  chosen?: string;
  choose: (agent?: string) => void;
  /** More to choose by. */
  children?: ReactNode;
}

/** Whose things are listed. */
export function AgentPick({ agents, chosen, choose, children }: Props) {
  if (agents.length < 2) return children ? <div className="agent-pick">{children}</div> : null;
  if (agents.length > FEW) {
    return (
      <div className="agent-pick">
        <AgentDrop agents={agents} chosen={chosen} choose={choose} />
        {children}
      </div>
    );
  }
  const total = agents.reduce((sum, agent) => sum + agent.size, 0);
  return (
    <div className="agent-pick" role="group" aria-label="Agent">
      <button aria-pressed={!chosen} onClick={() => choose()}>
        All agents <small>{total.toLocaleString()}</small>
      </button>
      {agents.map(({ id, name, size }) => (
        <button key={id} aria-pressed={chosen === id} onClick={() => choose(id)}>
          <AgentIcon id={id} size={15} />
          {name} <small>{size.toLocaleString()}</small>
        </button>
      ))}
      {children}
    </div>
  );
}
