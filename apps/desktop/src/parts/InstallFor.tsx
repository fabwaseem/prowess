// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { AgentRow } from "../bindings";
import { AgentIcon } from "./Icon";

interface Props {
  agents: AgentRow[];
  chosen: string[];
  choose: (ids: string[]) => void;
}

/** Which agents get what is installed next. */
export function InstallFor({ agents, chosen, choose }: Props) {
  return (
    <fieldset className="install-for">
      <legend>Install for</legend>
      {agents.map(({ id, name }) => {
        const on = chosen.includes(id);
        return (
          <button
            key={id}
            className="square"
            type="button"
            aria-label={name}
            title={on ? `${name}: yes` : `${name}: no`}
            aria-pressed={on}
            onClick={() => choose(on ? chosen.filter((one) => one !== id) : [...chosen, id])}
          >
            <AgentIcon id={id} size={16} />
          </button>
        );
      })}
      {agents.length === 0 && <span>no agent was found on this computer</span>}
    </fieldset>
  );
}
