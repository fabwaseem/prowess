// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { Plugins } from "../bindings";

/** How many plugins an agent has. `null` if Prowess does not look at them. */
export function pluginsOf({ agents, plugins }: Plugins, agent: string): number | null {
  if (!agents.some(([id]) => id === agent)) return null;
  return plugins.filter((plugin) => plugin.agent === agent).length;
}

/** Stands for a number that does not exist. */
export function Unknown({ why = "Prowess does not manage the plugins of this agent" }: { why?: string }) {
  return (
    <span role="img" aria-label="not managed" title={why}>
      –
    </span>
  );
}

/** For an agent that reads no folder on this computer. */
export const NO_SKILLS = "This app keeps its skills in your account, not on this computer";
