// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, ShieldBanIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { bySeverity, count } from "../api";
import type { AgentRow, FindingView } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Glyph } from "./Glyph";
import { AgentIcon } from "./Icon";
import { Notice } from "./Notice";

export interface BatchItem {
  id: number;
  name: string;
  /** Agents for which it changes. */
  agents: string[];
  /** Files that change, or commands that are run. */
  details: string[];
  /** To know before it is used. */
  notes: string[];
  findings: FindingView[];
  critical: boolean;
  /** Rules that forbid it. */
  refused: string[];
}

export interface Wording {
  verb: string;
  /** What they are, such as "MCP server". */
  what: string;
  /** Said above the list of files or commands. */
  detail: string;
  /** Said next to the buttons. */
  hint: string;
}

interface Props extends Wording {
  items: BatchItem[];
  left: string[];
  agents: AgentRow[];
  apply: (items: BatchItem[], allowCritical: boolean) => void;
  cancel: () => void;
}

/** What would happen to each of many, before it does. */
export function BatchPlan({ verb, what, detail, hint, items, left, agents, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const allowed = items.filter((item) => item.refused.length === 0);
  const refused = items.flatMap((item) => item.refused.map((why) => `${item.name}: ${why}`));
  const critical = allowed.some((item) => item.critical);
  const details = [...new Set(allowed.flatMap((item) => item.details))];
  const any = allowed.length > 0;
  return (
    <Dialog title={any ? `${verb} ${count(allowed.length, what)}` : "Nothing to change"} close={cancel}>
      {(leave) => (
        <>
          <div className="plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={refused} bad />
            <Notice icon={Alert02Icon} title="Left alone" lines={left} />
            <ul className="batch">
              {allowed.map((item) => (
                <li key={item.id}>
                  <Glyph name={item.name} size={28} />
                  <b>{item.name}</b>
                  {item.agents.map((id) => {
                    const name = agents.find((agent) => agent.id === id)?.name ?? id;
                    return (
                      <span key={id} role="img" aria-label={name} title={name}>
                        <AgentIcon id={id} size={16} />
                      </span>
                    );
                  })}
                  {item.findings.length > 0 && (
                    <Findings of={[...item.findings].sort(bySeverity)} label={`Findings in ${item.name}`} />
                  )}
                </li>
              ))}
            </ul>
            <Notice icon={Alert02Icon} title="Before you use them" lines={allowed.flatMap((item) => item.notes.map((note) => `${item.name}: ${note}`))} />
            {details.length > 0 && (
              <details>
                <summary>{detail}</summary>
                {details.map((line) => (
                  <code key={line} className="path">
                    {line}
                  </code>
                ))}
              </details>
            )}
          </div>
          {critical && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the critical
              findings and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{any && hint}</span>
            <button onClick={leave}>{any ? "Cancel" : "Back"}</button>
            {any && (
              <button
                className={verb === "Remove" ? "primary danger" : "primary"}
                disabled={critical && !accepted}
                onClick={() => apply(allowed, accepted)}
              >
                {verb}
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}
