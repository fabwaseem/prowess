// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, ShieldBanIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import type { TrialPlanView } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Notice } from "./Notice";
import { ServerWhat } from "./ServerWhat";

interface Props {
  plan: TrialPlanView;
  start: (allowCritical: boolean) => void;
  cancel: () => void;
}

/** Testing a server runs its code, so this says which before it does. */
export function TrialPlan({ plan, start, cancel }: Props) {
  const [accepted, setAccepted] = useState(false);
  const allowed = plan.refused.length === 0;
  const unset = plan.unset.length > 0 ? [`${plan.unset.join(", ")} is not set, so the test will probably end there.`] : [];
  return (
    <Dialog title={allowed ? `Test ${plan.name}` : `${plan.name} cannot be tested here`} close={cancel}>
      {(leave) => (
        <>
          <div className="plan server-plan">
            <Notice icon={ShieldBanIcon} title="Your policy does not allow this" lines={plan.refused} bad />
            <section>
              <h3>{plan.local ? "Prowess will run this program" : "Prowess will connect to"}</h3>
              <ServerWhat what={plan.what} values={plan.values} />
              {plan.findings.length > 0 && <Findings of={plan.findings} label={`Findings in ${plan.name}`} />}
              <p className="soft">
                {plan.local
                  ? "While it runs, it can do whatever you can do on this computer. Prowess asks what it offers, uses none of its tools, and stops it again."
                  : "It gets any keys shown above. Prowess asks what it offers and uses none of its tools."}
              </p>
            </section>
            <Notice icon={Alert02Icon} title="Before you test it" lines={unset} />
          </div>
          {allowed && plan.critical && (
            <label className="consent">
              <input type="checkbox" checked={accepted} onChange={() => setAccepted(!accepted)} />I have read the
              critical finding and want this anyway
            </label>
          )}
          <footer>
            <span className="soft">{allowed && "Your agents and their files stay as they are."}</span>
            <button onClick={leave}>{allowed ? "Cancel" : "Back"}</button>
            {allowed && (
              <button className="primary" disabled={plan.critical && !accepted} onClick={() => start(accepted)}>
                {plan.local ? "Start and test" : "Connect and test"}
              </button>
            )}
          </footer>
        </>
      )}
    </Dialog>
  );
}
