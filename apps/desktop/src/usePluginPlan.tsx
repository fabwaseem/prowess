// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useState } from "react";
import { api, count, type Run } from "./api";
import type { Overview, PluginPlanView, PluginRequest, PluginRow } from "./bindings";
import { PluginPlan } from "./parts/PluginPlan";

export type Chosen = Pick<PluginRow, "agent" | "id">;
export type AskPlugin = (request: PluginRequest) => void;

/** Two agents can have plugins with the same name. */
export const keyOf = ({ agent, id }: Chosen) => `${agent} ${id}`;

const isSwitch = (request: PluginRequest) => request.kind === "enable" || request.kind === "disable";
const doing = (request: PluginRequest) =>
  request.kind === "install" ? "Looking into the plugin" : isSwitch(request) ? "Changing it" : "Working out what would change";

interface Props {
  overview: Overview;
  busy: boolean;
  run: Run;
  /** Reads the plugins again. */
  changed: () => Promise<void>;
}

/** Changes to plugins: what is asked first, and the dialog for it. */
export function usePluginPlan({ overview, busy, run, changed }: Props) {
  const [wanted, setWanted] = useState<{ request: PluginRequest; plan: PluginPlanView }>();
  const nameOf = useCallback((id: string) => overview.agents.find((one) => one.id === id)?.name ?? id, [overview.agents]);
  const apply = useCallback(
    async (plan: PluginPlanView, allowCritical: boolean) => {
      try {
        const different = await api.applyPlugin(plan.id, allowCritical);
        if (different.length > 0) {
          const some = different.slice(0, 5).join(", ");
          return await Promise.reject<string>(
            `${plan.name} was installed, but not as you were shown. Different in ${count(different.length, "file")}: ${some}. Look at it before you use it.`,
          );
        }
      } finally {
        await changed();
      }
      return `Done. ${nameOf(plan.agent)} notices it when it starts again.`;
    },
    [changed, nameOf],
  );
  const ask: AskPlugin = useCallback(
    (request) =>
      // Turning it off or on again is undone by one more click, so nothing has to be confirmed.
      void run(doing(request), async () => {
        const plan = await api.planPlugin(request);
        if (isSwitch(request) && plan.refused.length === 0 && !plan.critical) return apply(plan, false);
        setWanted({ request, plan });
      }),
    [run, apply],
  );
  const confirm = (allowCritical: boolean) => {
    if (!wanted) return;
    const { plan } = wanted;
    setWanted(undefined);
    void run(`Waiting for ${nameOf(plan.agent)}. On a slow connection this takes some minutes`, () => apply(plan, allowCritical));
  };
  const dialogs = wanted && (
    <PluginPlan
      plan={wanted.plan}
      agent={nameOf(wanted.plan.agent)}
      busy={busy}
      inProject={!!overview.project}
      changeReach={(reach) => wanted.request.kind === "install" && ask({ ...wanted.request, reach })}
      openConnectors={() => void run("Opening the page", () => api.openConnectors(wanted.plan.agent))}
      apply={confirm}
      cancel={() => {
        setWanted(undefined);
        void api.discard();
      }}
    />
  );
  return { ask, nameOf, dialogs };
}
