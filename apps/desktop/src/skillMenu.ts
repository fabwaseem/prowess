// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Add01Icon,
  Copy01Icon,
  Delete02Icon,
  EyeIcon,
  FolderOpenIcon,
  PackageReceiveIcon,
  PauseIcon,
  PlayIcon,
  Refresh01Icon,
} from "@hugeicons/core-free-icons";
import { api, type Ask, type Run, takesSkills } from "./api";
import type { AgentRow, SkillRow } from "./bindings";
import type { MenuItem } from "./parts/Menu";

/** Agents on this computer that could be given a skill but do not see it. */
export const couldUse = (skill: SkillRow, agents: AgentRow[]) =>
  skill.source && skill.condition !== "disabled" && skill.condition !== "unmanaged" && skill.neededBy.length === 0
    ? agents.filter((agent) => agent.found && takesSkills(agent) && !skill.visibleTo.includes(agent.id))
    : [];

interface Hands {
  agents: AgentRow[];
  busy: boolean;
  inProject: boolean;
  ask: Ask;
  run: Run;
  show: (skill: string) => void;
}

/** Everything that can be done with one skill. */
export function skillMenu(skill: SkillRow, { agents, busy, inProject, ask, run, show }: Hands): MenuItem[] {
  const { name, condition } = skill;
  const names = [name];
  const items: MenuItem[] = [{ icon: EyeIcon, label: "Show details", act: () => show(name) }];
  if (condition !== "disabled") {
    items.push({
      icon: FolderOpenIcon,
      label: "Show in folder",
      act: () => void run("Opening the folder", () => api.reveal(name)),
    });
  }
  items.push({
    icon: Copy01Icon,
    label: "Copy name",
    act: () => void run("Copying", () => navigator.clipboard.writeText(name)),
  });
  couldUse(skill, agents).forEach((agent, index) =>
    items.push({
      icon: Add01Icon,
      label: `Give to ${agent.name}`,
      apart: index === 0,
      off: busy,
      act: () => ask({ kind: "extend", names, agents: [agent.id] }),
    }),
  );
  // Elsewhere it happens by itself; here it would add a file to the project.
  if (condition === "unmanaged" && inProject) {
    items.push({ icon: PackageReceiveIcon, label: "Find source and take over", apart: true, off: busy, act: () => ask({ kind: "adopt", names }) });
  } else if (condition === "disabled") {
    items.push({ icon: PlayIcon, label: "Enable", apart: true, off: busy, act: () => ask({ kind: "enable", names }) });
  } else if (condition !== "unmanaged") {
    items.push(
      { icon: Refresh01Icon, label: "Update", apart: true, off: busy, act: () => ask({ kind: "update", names }) },
      { icon: PauseIcon, label: "Disable", off: busy, act: () => ask({ kind: "disable", names }) },
    );
  }
  items.push({ icon: Delete02Icon, label: "Remove", danger: true, apart: condition === "unmanaged" && !inProject, keys: "Del", off: busy, act: () => ask({ kind: "remove", names }) });
  return items;
}
