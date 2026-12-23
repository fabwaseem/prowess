// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useState } from "react";
import { api, type Run } from "./api";
import type { ServerHolder, TrialPlanView, TrialView } from "./bindings";
import { TrialPlan } from "./parts/TrialPlan";

export interface Tried {
  running: boolean;
  /** Why it could not even be tried. */
  error?: string;
  result?: TrialView;
  blockingRule: string | null;
}

/** Something else under the same name was not tested. */
const keyOf = (name: string, copy: ServerHolder) => JSON.stringify([name, copy.agent, copy.path, copy.what, copy.values]);

export interface Trials {
  of: (name: string, copy: ServerHolder) => Tried | undefined;
  ask: (name: string, copy: ServerHolder) => void;
}

/**
 * Tests of servers. They can take a minute, so the rest of the window stays
 * usable meanwhile, and what came of them is there after looking elsewhere.
 */
export function useTrials(run: Run) {
  const [tried, setTried] = useState<Record<string, Tried>>({});
  const [plan, setPlan] = useState<{ key: string; view: TrialPlanView }>();

  const ask: Trials["ask"] = (name, copy) =>
    void run("Reading what would start", async () => {
      setPlan({ key: keyOf(name, copy), view: await api.planTrial(name, copy.agent, copy.path) });
    });
  const start = async (allowCritical: boolean) => {
    if (!plan) return;
    const { key, view } = plan;
    const { blockingRule } = view;
    const tell = (one: Omit<Tried, "blockingRule">) => setTried((all) => ({ ...all, [key]: { ...one, blockingRule } }));
    setPlan(undefined);
    tell({ running: true });
    try {
      tell({ running: false, result: await api.tryServer(view.id, allowCritical) });
    } catch (error) {
      tell({ running: false, error: String(error) });
    }
  };
  const cancel = () => {
    setPlan(undefined);
    void api.discard();
  };
  return {
    of: (name: string, copy: ServerHolder) => tried[keyOf(name, copy)],
    ask,
    dialog: plan && <TrialPlan plan={plan.view} start={(allowCritical) => void start(allowCritical)} cancel={cancel} />,
  };
}
