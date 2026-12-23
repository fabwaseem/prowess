// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, ShieldBanIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import type { AgentRow, ServerPlanView } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { AgentIcon } from "./Icon";
import { Notice } from "./Notice";
import { ServerWhat } from "./ServerWhat";
import { suggested, Together } from "./Together";

export const VERBS: Record<string, string> = {
  add: "Add",
  replace: "Replace",
  remove: "Remove",
  enable: "Turn on",
  disable: "Turn off",
};

interface Props {
  plan: ServerPlanView;
  agents: AgentRow[];
  apply: (allowCritical: boolean, also: string[]) => void;
  cancel: () => void;
}

/** What the agents will start or connect to, and what speaks against it. */
export function WhatRuns({ of: plan }: { of: ServerPlanView }) {
  const unset = plan.unset.length > 0 ? [`Set ${plan.unset.join(", ")} before you start the agent.`] : [];
  return (
    <>
      {plan.what && (
        <section>
          <h3>{plan.local ? "The agents will run this program" : "The agents will connect to"}</h3>
          <ServerWhat what={plan.what} values={plan.values} />
          {plan.findings.length > 0 ? (
            <Findings of={plan.findings} label={`Findings in ${plan.name}`} />
          ) : (
            <p className="soft">
              No known danger signs. That does not prove it is safe: {plan.local ? "the program can do whatever you can do on this computer." : "it gets what the agent sends to it."}
            </p>
          )}
        </section>
      )}
      <Notice icon={Alert02Icon} title="Before you use it" lines={[...unset, ...plan.notes]} />
    </>
  );
}

export function ServerPlan({ plan, agents, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const [also, setAlso] = useState<ReadonlySet<string>>(() => suggested(plan.related));
  const kinds = new Set(plan.steps.map((step) => step.kind));
  const verb = kinds.size === 1 ? VERBS[[...kinds][0]!]! : "Change";
  const allowed = plan.steps.length > 0 && plan.refused.length === 0;
  return (
    <Dialog title={allowed ? `${verb} ${plan.name}` : plan.refused.length > 0 ? `${plan.name} cannot be used here` : "Nothing to change"} close={cancel}>
      {(leave) => (
        <>
          <div className="plan server-plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={plan.refused} bad />
            {!allowed && plan.skipped.length === 0 && plan.refused.length === 0 && <p>These agents have it like this already.</p>}
            <Notice icon={Alert02Icon} title="Left alone" lines={plan.skipped} />
            {allowed && <WhatRuns of={plan} />}
            {allowed && <Together of={plan.related} what="skill" agents={agents} chosen={also} choose={setAlso} />}
            {allowed && (
              <section>
                <h3>Files that change</h3>
                <ul className="server-steps">
                  {plan.steps.map((step) => (
                    <li key={step.path + step.agents.join()}>
                      <span className="step-agents">
                        {step.agents.map((id) => (
                          <span key={id}>
                            <AgentIcon id={id} size={16} />
                            {agents.find((agent) => agent.id === id)?.name ?? id}
                          </span>
                        ))}
                        {step.kind === "replace" && <span className="tag warn">Replaces its own</span>}
                      </span>
                      <code className="path">{step.path}</code>
                    </li>
                  ))}
                </ul>
              </section>
            )}
          </div>
          {allowed && plan.critical && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the
              critical finding and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{allowed && "Everything else in these files stays as it is."}</span>
            <button onClick={leave}>{allowed ? "Cancel" : "Back"}</button>
            {allowed && (
              <button
                className={verb === "Remove" ? "primary danger" : "primary"}
                disabled={plan.critical && !accepted}
                onClick={() => apply(accepted, [...also])}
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
