// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { LinkSquare02Icon } from "@hugeicons/core-free-icons";
import type { PluginParts } from "../bindings";
import { Code } from "./Code";
import { Icon } from "./Icon";

interface Props {
  parts: PluginParts;
  /** Only for agents whose account has such a page. */
  openConnectors?: () => void;
}

/** Everything that a plugin brings, by name. */
export function PluginInside({ parts, openConnectors }: Props) {
  const lists: [string, string[]][] = [
    ["Skills", parts.skills],
    ["Commands", parts.commands],
    ["Subagents", parts.subagents],
    ["Language servers", parts.languages],
    ["Programs", parts.programs],
    ["Code that runs in the agent", parts.code],
  ];
  const runs: [string, [string, string][]][] = [
    ["Runs by itself", parts.hooks],
    ["MCP servers", parts.servers],
  ];
  const isEmpty = Object.values(parts).every((names) => names.length === 0);
  return (
    <div className="plugin-inside">
      {isEmpty && <p className="soft">Prowess found nothing in it that it knows.</p>}
      {lists.map(([what, names]) => names.length > 0 && <Names key={what} what={what} names={names} />)}
      {runs.map(
        ([what, rows]) =>
          rows.length > 0 && (
            <section key={what}>
              <h3>{what}</h3>
              <dl>
                {rows.map(([name, text], index) => (
                  <div key={index}>
                    <dt>{name}</dt>
                    <dd>
                      <code>
                        <Code text={text} language={/^https?:/.test(text) ? undefined : "bash"} />
                      </code>
                    </dd>
                  </div>
                ))}
              </dl>
            </section>
          ),
      )}
      {parts.connectors.length > 0 && (
        <>
          <Names what="Connectors" names={parts.connectors} />
          <p className="soft">These services are connected in your online account, not on this computer.</p>
          {openConnectors && (
            <button onClick={openConnectors}>
              <Icon of={LinkSquare02Icon} size={15} />
              Manage them in your account
            </button>
          )}
        </>
      )}
    </div>
  );
}

function Names({ what, names }: { what: string; names: string[] }) {
  return (
    <section>
      <h3>
        {what} <small>{names.length}</small>
      </h3>
      <ul className="names">
        {names.map((name) => (
          <li key={name}>{name}</li>
        ))}
      </ul>
    </section>
  );
}
