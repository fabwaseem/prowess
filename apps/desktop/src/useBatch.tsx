// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useState } from "react";
import { api, type Run } from "./api";
import type { AgentRow } from "./bindings";
import { type BatchItem, BatchPlan, type Wording } from "./parts/BatchPlan";

export interface Batch extends Wording {
  items: BatchItem[];
  /** What cannot be done, and why. */
  left: string[];
}

interface Props {
  agents: AgentRow[];
  run: Run;
  /** Does one of them. */
  apply: (id: number, allowCritical: boolean) => Promise<void>;
  /** Reads everything again. */
  changed: () => Promise<void>;
}

/** Many changes with one yes. One that fails does not stop the others. */
export function useBatch({ agents, run, apply, changed }: Props) {
  const [batch, setBatch] = useState<Batch>();
  const askMany = useCallback(
    (make: () => Promise<Batch>) => void run("Working out what would change", async () => setBatch(await make())),
    [run],
  );
  const confirm = (items: BatchItem[], allowCritical: boolean) => {
    setBatch(undefined);
    void run("Making the changes", async () => {
      const failed: string[] = [];
      try {
        for (const { id, name } of items) {
          await apply(id, allowCritical).catch((error: unknown) => failed.push(`${name}: ${String(error)}`));
        }
      } finally {
        await changed();
      }
      if (failed.length > 0) {
        return Promise.reject<string>(`${items.length - failed.length} of ${items.length} done. ${failed.join(" ")}`);
      }
      return "Done. Agents notice it when they start again.";
    });
  };
  const dialog = batch && (
    <BatchPlan
      {...batch}
      agents={agents}
      apply={confirm}
      cancel={() => {
        setBatch(undefined);
        void api.discard();
      }}
    />
  );
  return { askMany, dialog };
}
