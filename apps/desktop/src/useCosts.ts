// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useMemo, useState } from "react";
import { api } from "./api";
import type { AgentRow, CostView } from "./bindings";

/** What the agents on this computer read at the start. `reads` counts how often everything was read. */
export function useCosts(agents: AgentRow[], reads: number) {
  const [costs, setCosts] = useState<CostView[]>();
  const [failed, setFailed] = useState<string>();
  const found = useMemo(() => agents.filter((agent) => agent.found), [agents]);
  const ids = found.map((agent) => agent.id).join();
  useEffect(() => {
    let current = true;
    api.costs(ids ? ids.split(",") : []).then(
      (next) => {
        if (!current) return;
        setCosts(next);
        setFailed(undefined);
      },
      (error) => current && setFailed(String(error)),
    );
    return () => {
      current = false;
    };
  }, [ids, reads]);
  return { costs, failed, found };
}

/** More skills than the agent has room for in its list. */
export const isTooLong = ({ skillList, skillLimit }: CostView) => skillLimit !== null && skillList > skillLimit;
