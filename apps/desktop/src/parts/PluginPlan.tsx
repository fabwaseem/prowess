// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ShieldBanIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { bySeverity, plainSource } from "../api";
import type { PluginPlanView } from "../bindings";
import { Code } from "./Code";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Notice } from "./Notice";
import { PluginInside } from "./PluginInside";
import { HAS_CONNECTORS } from "./PluginPanel";

export const VERBS: Record<string, string> = {
  install: "Install",
  enable: "Turn on",
  disable: "Turn off",
  remove: "Remove",
  update: "Update",
};

const REACHES = {
  user: "In all your projects",
  project: "For everybody in this project",
  local: "Only for you, in this project",
};

interface Props {
  plan: PluginPlanView;
  agent: string;
  busy: boolean;
  inProject: boolean;
  changeReach: (reach: string) => void;
  openConnectors: () => void;
  apply: (allowCritical: boolean) => void;
  cancel: () => void;
}

/** What is in the plugin and what will happen, before it does. */
export function PluginPlan({ plan, agent, busy, inProject, changeReach, openConnectors, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const verb = VERBS[plan.kind]!;
  const installs = plan.kind === "install";
  const allowed = plan.refused.length === 0;
  return (
    <Dialog title={allowed ? `${verb} ${plan.name}` : `${plan.name} cannot be used here`} close={cancel}>
      {(leave) => (
        <>
          <div className="plan plugin-plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={plan.refused} bad />
            {plan.source && (
              <p className="soft">
                For {agent}, from {plainSource(plan.source)}
                {plan.revision && (
                  <>
                    {" "}
                    at <code>{plan.revision.slice(0, 7)}</code>
                  </>
                )}
              </p>
            )}
            {plan.kind === "remove" && <p>{agent} removes it with everything it brought.</p>}
            {plan.kind === "update" && (
              <p>{agent} gets the newest version. Look at its danger signs again afterwards: an update can bring anything.</p>
            )}
            {installs && (
              <>
                <PluginInside parts={plan.parts} openConnectors={HAS_CONNECTORS.has(plan.agent) ? openConnectors : undefined} />
                <section>
                  <h3>Safety</h3>
                  {plan.findings.length > 0 ? (
                    <Findings of={[...plan.findings].sort(bySeverity)} label={`Findings in ${plan.name}`} />
                  ) : (
                    <p className="soft">No known danger signs. That does not prove it is safe.</p>
                  )}
                </section>
              </>
            )}
            {installs && inProject && plan.agent === "claude-code" && (
              <label className="answer">
                <span>Where it works</span>
                <select value={plan.reach} disabled={busy} onChange={(event) => changeReach(event.target.value)}>
                  {Object.entries(REACHES).map(([id, label]) => (
                    <option key={id} value={id}>
                      {label}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {allowed && (
              <details>
                <summary>What Prowess will run</summary>
                {plan.commands.map((command) => (
                  <code key={command} className="command">
                    <Code text={command} language="bash" />
                  </code>
                ))}
              </details>
            )}
          </div>
          {allowed && plan.critical && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the critical
              finding and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{allowed && `${agent} does this itself, so it is not under History.`}</span>
            <button onClick={leave}>{allowed ? "Cancel" : "Back"}</button>
            {allowed && (
              <button
                className={plan.kind === "remove" ? "primary danger" : "primary"}
                disabled={busy || (plan.critical && !accepted)}
                onClick={() => apply(accepted)}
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
