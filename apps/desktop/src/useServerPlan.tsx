// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useState } from "react";
import { api, type Run } from "./api";
import type { Overview, ServerPlanView, ServerRequest, Servers } from "./bindings";
import { ServerForm, type Wanted } from "./parts/ServerForm";
import { ServerPlan } from "./parts/ServerPlan";
import { useBatch } from "./useBatch";

export type AskServer = (request: ServerRequest) => void;

/** Agents on this computer that can have servers here, and any that has one anyway. */
export function serverAgents(overview: Overview, found: Servers) {
  const holders = new Set(found.servers.flatMap((server) => server.copies.map((copy) => copy.agent)));
  const able = new Set(found.agents.map((agent) => agent.id));
  return overview.agents.filter((agent) => holders.has(agent.id) || (agent.found && able.has(agent.id)));
}

const MANY: Record<string, string> = { share: "Give", remove: "Remove", enable: "Turn on", disable: "Turn off" };

interface Props {
  overview: Overview;
  servers?: Servers;
  run: Run;
  /** Reads everything again. */
  changed: () => Promise<void>;
  /** After a change was made. */
  done?: (plan: ServerPlanView) => void;
}

/** Changes to servers: what is asked first, and the dialogs for it. */
export function useServerPlan({ overview, servers, run, changed, done }: Props) {
  const [wanted, setWanted] = useState<Wanted>();
  const [plan, setPlan] = useState<ServerPlanView>();
  const ask: AskServer = useCallback(
    (request) => void run("Working out what would change", async () => setPlan(await api.planServer(request))),
    [run],
  );
  const apply = (allowCritical: boolean, also: string[]) =>
    void run("Making the changes", async () => {
      if (!plan) return;
      setPlan(undefined);
      try {
        await api.applyServer(plan.id, allowCritical, also);
      } finally {
        await changed();
      }
      done?.(plan);
      return "Done. Agents notice it when they start again.";
    });
  const many = useBatch({
    agents: overview.agents,
    run,
    changed,
    apply: (id, allowCritical) => api.applyServer(id, allowCritical, []),
  });
  const askAll = (requests: ServerRequest[]) =>
    many.askMany(async () => {
      const [plans, failed] = await api.planServers(requests);
      const of = (plan: ServerPlanView, lines: string[]) => lines.map((line) => `${plan.name}: ${line}`);
      return {
        verb: MANY[requests[0]!.kind] ?? "Change",
        what: "MCP server",
        detail: "Files that change",
        hint: "Each can be undone under History.",
        items: plans.filter((plan) => plan.steps.length > 0).map((plan) => ({
          id: plan.id,
          name: plan.name,
          agents: plan.steps.flatMap((step) => step.agents),
          details: plan.steps.map((step) => step.path),
          notes: [
            ...plan.notes,
            ...(plan.unset.length > 0 ? [`set ${plan.unset.join(", ")} before you start the agent`] : []),
            ...(plan.related.length > 0 ? [`the skill that goes with it stays: ${plan.related.map((one) => one.name).join(", ")}`] : []),
          ],
          findings: plan.findings,
          critical: plan.critical,
          refused: plan.refused,
        })),
        left: [...failed, ...plans.flatMap((plan) => of(plan, plan.skipped))],
      };
    });
  const cancel = () => {
    setPlan(undefined);
    void api.discard();
  };
  const able = new Set(servers?.agents.map((agent) => agent.id));
  const dialogs = (
    <>
      {wanted && servers && (
        <ServerForm
          wanted={wanted}
          agents={serverAgents(overview, servers).filter((agent) => able.has(agent.id))}
          start={overview.defaultAgents}
          plan={ask}
          close={() => setWanted(undefined)}
        />
      )}
      {many.dialog}
      {plan && <ServerPlan plan={plan} agents={overview.agents} apply={apply} cancel={cancel} />}
    </>
  );
  return { ask, askAll, choose: setWanted, dialogs };
}
