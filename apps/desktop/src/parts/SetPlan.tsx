// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, LibraryIcon, Plug01Icon, PuzzleIcon, ShieldBanIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import type { MemberView, SetPlanView } from "../bindings";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";
import { Notice } from "./Notice";
import { memberKey, shortName } from "./SetForm";

export const KIND_ICONS: Record<string, typeof LibraryIcon> = { skill: LibraryIcon, server: Plug01Icon, plugin: PuzzleIcon };
export const KIND_NAMES: Record<string, string> = { skill: "skill", server: "MCP server", plugin: "plugin" };

export function Members({ of }: { of: MemberView[] }) {
  return (
    <ul className="members">
      {of.map((one) => (
        <li key={memberKey(one)} data-off={one.on === false || undefined} data-gone={one.on === null || undefined} title={one.on === null ? "Not installed any more" : one.name}>
          <span role="img" aria-label={KIND_NAMES[one.kind]}>
            <Icon of={KIND_ICONS[one.kind]!} size={14} />
          </span>
          {shortName(one)}
        </li>
      ))}
    </ul>
  );
}

interface Props {
  plan: SetPlanView;
  apply: (allowCritical: boolean) => void;
  cancel: () => void;
}

/** What would be turned on and off, before it is. */
export function SetPlan({ plan, apply, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const { name, changes, left, critical, refused } = plan;
  const on = changes.filter((one) => one.on);
  const off = changes.filter((one) => !one.on);
  const any = changes.length > 0;
  return (
    <Dialog title={any ? `What changes with ${name}` : "Nothing to change"} close={cancel}>
      {(leave) => (
        <>
          <div className="plan set-plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={refused} bad />
            <Notice icon={Alert02Icon} title="Critical danger signs. Read them under Safety first" lines={critical} bad />
            {on.length > 0 && (
              <>
                <h3>Turns on</h3>
                <Members of={on} />
              </>
            )}
            {off.length > 0 && (
              <>
                <h3>Turns off</h3>
                <Members of={off.map((one) => ({ ...one, on: true }))} />
              </>
            )}
            <Notice icon={Alert02Icon} title="Left alone" lines={left} />
          </div>
          {critical.length > 0 && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the critical
              findings and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{any && "Nothing is removed. Agents notice it when they start again."}</span>
            <button onClick={leave}>{any ? "Cancel" : "Back"}</button>
            {any && (
              <button
                className="primary"
                disabled={refused.length > 0 || (critical.length > 0 && !accepted)}
                onClick={() => apply(accepted)}
              >
                Switch
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}
