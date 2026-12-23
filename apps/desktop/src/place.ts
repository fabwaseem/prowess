// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useMemo, useState } from "react";
import { isSerious } from "./api";
import type { AgentRow, Scanned, SkillRow, Update } from "./bindings";

export type Page =
  | "Home"
  | "Skills"
  | "MCP servers"
  | "Plugins"
  | "Discover skills"
  | "Discover MCP servers"
  | "Discover plugins"
  | "Instructions"
  | "Sets"
  | "Agents"
  | "Project"
  | "Context"
  | "Safety"
  | "Health"
  | "History"
  | "Settings";

/** Which skills are listed. */
export type Filter = "all" | "updates" | "risky" | "changed" | "disabled" | "foreign" | `agent:${string}`;

export interface Place {
  page: Page;
  filter: Filter;
}

export const FILTERS = {
  all: "All skills",
  updates: "Updates",
  risky: "Danger signs",
  changed: "Changed on disk",
  disabled: "Disabled",
  foreign: "From other tools",
} as const;

export const filterName = (filter: Filter, agents: AgentRow[]) =>
  filter in FILTERS
    ? FILTERS[filter as keyof typeof FILTERS]
    : (agents.find((agent) => filter === `agent:${agent.id}`)?.name ?? filter.slice(6));

export type Test = (skill: SkillRow, filter: Filter) => boolean;

export const tester =
  (scan?: ReadonlyMap<string, Scanned>, updates?: ReadonlyMap<string, Update>): Test =>
  ({ name, condition, visibleTo }, filter) => {
    switch (filter) {
      case "all":
        return true;
      case "updates":
        return !!updates?.get(name)?.ready;
      case "risky":
        return !!scan?.get(name)?.findings.some(isSerious);
      case "changed":
        return condition === "edited" || condition === "missing";
      case "disabled":
        return condition === "disabled";
      case "foreign":
        return condition === "unmanaged";
      default:
        return visibleTo.includes(filter.slice(6));
    }
  };

/** Where the user has been, for going back and forward. */
export function useTrail(start: Place) {
  const [trail, setTrail] = useState({ places: [start], at: 0 });
  const go = useCallback(
    (next: Place) =>
      setTrail(({ places, at }) => {
        const now = places[at]!;
        if (now.page === next.page && now.filter === next.filter) return { places, at };
        return { places: [...places.slice(0, at + 1), next], at: at + 1 };
      }),
    [],
  );
  const step = useCallback(
    (by: 1 | -1) => setTrail(({ places, at }) => ({ places, at: Math.min(places.length - 1, Math.max(0, at + by)) })),
    [],
  );
  const { places, at } = trail;
  return useMemo(
    () => ({ place: places[at]!, go, step, canGoBack: at > 0, canGoForward: at < places.length - 1 }),
    [places, at, go, step],
  );
}
