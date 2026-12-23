// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon } from "@hugeicons/core-free-icons";
import type { GuidePlan } from "../bindings";
import { Dialog } from "./Dialog";
import { AgentIcon } from "./Icon";
import { Notice } from "./Notice";

const HOW: Record<string, (file: string, from: string) => string> = {
  refer: (file, from) => `Gets ${file}, which points to ${from}`,
  add: (file, from) => `${file} gets a first line that points to ${from}. The rest stays`,
  copy: (file) => `Gets a copy as ${file}`,
};

interface Props {
  plan: GuidePlan;
  nameOf: (agent: string) => string;
  apply: () => void;
  close: () => void;
}

/** What would be written so that every agent knows what is in one file. */
export function GuideShare({ plan, nameOf, apply, close }: Props) {
  const any = plan.shares.length > 0;
  return (
    <Dialog title={any ? `Share ${plan.from}` : "Nothing to do"} close={close}>
      {(leave) => (
        <>
          <div className="plan set-plan">
            <ul className="guide-shares">
              {plan.shares.map((share) => (
                <li key={share.agent}>
                  <AgentIcon id={share.agent} size={20} />
                  <div>
                    <b>{nameOf(share.agent)}</b>
                    <small>{HOW[share.kind]?.(share.file, plan.from)}</small>
                  </div>
                </li>
              ))}
            </ul>
            {plan.fine.length > 0 && <p className="soft">{plan.fine.map(nameOf).join(", ")} already read what it says.</p>}
            <Notice icon={Alert02Icon} title="Left alone" lines={plan.left.map(([agent, why]) => `${nameOf(agent)}: ${why}`)} />
          </div>
          <footer>
            <span className="soft">{any && "You can take this back under Earlier versions."}</span>
            <button onClick={leave}>{any ? "Cancel" : "Back"}</button>
            {any && (
              <button className="primary" onClick={apply}>
                Share
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}
