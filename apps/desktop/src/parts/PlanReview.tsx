// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, ShieldBanIcon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, count, plainSource } from "../api";
import type { AgentRow, ItemView, PlanView, ServerPlanView } from "../bindings";
import { Compare } from "./Compare";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Glyph } from "./Glyph";
import { AgentIcon } from "./Icon";
import { Notice } from "./Notice";
import { VERBS as SERVER_VERBS, WhatRuns } from "./ServerPlan";
import { suggested, Together } from "./Together";

const VERBS: Record<string, string> = {
  install: "Install",
  update: "Update",
  repair: "Extend or repair",
  remove: "Remove",
  disable: "Disable",
  enable: "Enable",
  restore: "Restore",
  adopt: "Take over",
};

interface Props {
  plan: PlanView;
  agents: AgentRow[];
  apply: (allowCritical: boolean, also: string[]) => void;
  cancel: () => void;
}

export function PlanReview({ plan, agents, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const [also, setAlso] = useState<ReadonlySet<string>>(() => suggested(plan.related));
  const verbs = new Set([
    ...plan.items.map((item) => VERBS[item.action] ?? "Change"),
    ...plan.servers.flatMap((server) => server.steps.map((step) => (step.kind === "add" ? "Install" : SERVER_VERBS[step.kind]!))),
  ]);
  const verb = verbs.size === 1 ? [...verbs][0]! : "Change";
  const what = [
    plan.items.length > 0 && count(plan.items.length, "skill"),
    plan.servers.length > 0 && count(plan.servers.length, "server"),
  ].filter(Boolean);
  const allowed = what.length > 0 && plan.refused.length === 0;
  const removes = verb === "Remove";

  return (
    <Dialog
      wide={plan.items.some((item) => item.action === "update")}
      title={allowed ? "Review the changes" : "Nothing can be changed"}
      close={cancel}
    >
      {(leave) => (
        <>
          <div className="plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={plan.refused} bad />
            <Notice icon={Alert02Icon} title={`Left alone: ${plan.skipped.length}`} lines={plan.skipped} />
            {plan.items.map((item) => (
              <Item key={item.name} plan={plan.id} item={item} agents={agents} />
            ))}
            {plan.servers.map((server) => (
              <Server key={server.name + server.steps[0]?.kind} plan={server} agents={agents} />
            ))}
            {allowed && <Together of={plan.related} what="server" agents={agents} chosen={also} choose={removes ? setAlso : undefined} />}
          </div>
          {allowed && plan.critical.length > 0 && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the critical findings in{" "}
              {plan.critical.join(", ")} and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{allowed && "Nothing changes until you confirm."}</span>
            <button onClick={leave}>{allowed ? "Cancel" : "Back"}</button>
            {allowed && (
              <button
                className={removes ? "primary danger" : "primary"}
                disabled={plan.critical.length > 0 && !accepted}
                onClick={() => apply(accepted, removes ? [...also] : [])}
              >
                {verb} {what.join(" and ")}
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}

/** What its authors wrote about their changes, if its source tells. */
function News({ plan, name }: { plan: number; name: string }) {
  const [titles, setTitles] = useState<string[]>([]);
  useEffect(() => {
    let current = true;
    // It is only an extra: the changes themselves are shown below.
    api.news(plan, name).then(
      (found) => current && setTitles(found),
      () => {},
    );
    return () => {
      current = false;
    };
  }, [plan, name]);
  if (titles.length === 0) return null;
  return (
    <ul className="news" aria-label={`What is new in ${name}`}>
      {titles.map((title, index) => (
        <li key={index}>{title}</li>
      ))}
    </ul>
  );
}

function Server({ plan, agents }: { plan: ServerPlanView; agents: AgentRow[] }) {
  const ids = [...new Set(plan.steps.flatMap((step) => step.agents))];
  return (
    <section className="plan-item">
      <Glyph name={plan.name} size={40} />
      <div className="server-plan">
        <h3>
          {SERVER_VERBS[plan.steps[0]?.kind ?? "add"]} {plan.name} <span className="tag">MCP server</span>
        </h3>
        <ul className="agent-tags" aria-label="For">
          {ids.map((id) => (
            <li key={id}>
              <AgentIcon id={id} size={15} />
              {agents.find((agent) => agent.id === id)?.name ?? id}
            </li>
          ))}
        </ul>
        {plan.steps.map((step) => (
          <code className="path" key={step.path}>
            {step.path}
          </code>
        ))}
        <WhatRuns of={plan} />
      </div>
    </section>
  );
}

function Item({ plan, item, agents }: { plan: number; item: ItemView; agents: AgentRow[] }) {
  const files = [
    ...item.added.map((file) => ["added", file] as const),
    ...item.changed.map((file) => ["changed", file] as const),
    ...item.removed.map((file) => ["removed", file] as const),
  ];
  const moved = item.from && item.to && item.from !== item.to;
  return (
    <section className="plan-item">
      <Glyph name={item.name} size={40} />
      <div>
        <h3>
          {VERBS[item.action] ?? item.action} {item.name}
          <span className="version">{moved ? `${item.from} to ${item.to}` : (item.to ?? item.from)}</span>
        </h3>
        {item.source && <p className="soft">From {plainSource(item.source)}</p>}
        {item.neededBy.length > 0 && <p>Needed by {item.neededBy.join(", ")}</p>}
        {item.agents.length > 0 && (
          <ul className="agent-tags" aria-label="For">
            {item.agents.map((id) => (
              <li key={id}>
                <AgentIcon id={id} size={15} />
                {agents.find((agent) => agent.id === id)?.name ?? id}
              </li>
            ))}
          </ul>
        )}
        {item.folders.map((folder) => (
          <code className="path" key={folder}>
            {folder}/{item.name}
          </code>
        ))}
        {item.action === "update" && <News plan={plan} name={item.name} />}
        {item.action === "update" && files.length > 0 && (
          <div className="changed-files">
            {files.map(([kind, file]) => (
              <Compare key={file} plan={plan} name={item.name} path={file} kind={kind} />
            ))}
          </div>
        )}
        {item.findings.length > 0 && <Findings of={item.findings} label={`Findings in ${item.name}`} />}
        {item.action === "install" && item.findings.length === 0 && (
          <p className="soft">No known danger signs. That does not prove it is safe.</p>
        )}
      </div>
    </section>
  );
}
