// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Cancel01Icon } from "@hugeicons/core-free-icons";
import { type ReactNode, useCallback, useState } from "react";
import { count } from "../api";
import type { AgentRow } from "../bindings";
import { Icon } from "./Icon";
import { Menu } from "./Menu";

interface Props {
  size: number;
  /** What was chosen, such as "skill". */
  what: string;
  clear: () => void;
  children: ReactNode;
}

/** What can be done with everything that is chosen. */
export function Bulk({ size, what, clear, children }: Props) {
  if (size === 0) return null;
  return (
    <div className="bulk" role="group" aria-label={`For ${count(size, `chosen ${what}`)}`}>
      <b>{size} chosen</b>
      {children}
      <button className="square" aria-label="Choose none" onClick={clear}>
        <Icon of={Cancel01Icon} size={15} />
      </button>
    </div>
  );
}

interface GiveProps {
  /** Agents that lack at least one, and how many. */
  takers: { agent: AgentRow; size: number }[];
  busy: boolean;
  give: (agent: string) => void;
}

/** A list of agents that opens above its button. */
export function GiveTo({ takers, busy, give }: GiveProps) {
  const [at, setAt] = useState<{ x: number; y: number }>();
  const close = useCallback(() => setAt(undefined), []);
  if (takers.length === 0) return null;
  return (
    <>
      <button
        disabled={busy}
        aria-haspopup="menu"
        aria-expanded={!!at}
        onClick={(event) => {
          const { left, top } = event.currentTarget.getBoundingClientRect();
          setAt({ x: left, y: top - 8 });
        }}
      >
        <Icon of={Add01Icon} size={16} />
        Give to
      </button>
      {at && (
        <Menu
          label="Give to"
          above
          {...at}
          close={close}
          items={takers.map(({ agent, size }) => ({
            icon: Add01Icon,
            agent: agent.id,
            label: agent.name,
            note: `${size} new`,
            act: () => give(agent.id),
          }))}
        />
      )}
    </>
  );
}
