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
import { api, type Ask, type Run } from "./api";
import type { AgentRow, SkillRow } from "./bindings";
import type { MenuItem } from "./parts/Menu";

/** Agents on this computer that could be given a skill but do not see it. */
export const couldUse = (skill: SkillRow, agents: AgentRow[]) =>
  skill.source && skill.condition !== "disabled" && skill.condition !== "unmanaged" && skill.neededBy.length === 0
    ? agents.filter((agent) => agent.found && !skill.visibleTo.includes(agent.id))
    : [];

interface Hands {
  agents: AgentRow[];
  busy: boolean;
  ask: Ask;
  run: Run;
  show: (skill: string) => void;
}

/** Everything that can be done with one skill. */
export function skillMenu(skill: SkillRow, { agents, busy, ask, run, show }: Hands): MenuItem[] {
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
      act: () => ask({ kind: "extend", name, agents: [agent.id] }),
    }),
  );
  if (condition === "unmanaged") {
    items.push({ icon: PackageReceiveIcon, label: "Find source and take over", apart: true, off: busy, act: () => ask({ kind: "adopt", names }) });
    return items;
  }
  if (condition === "disabled") {
    items.push({ icon: PlayIcon, label: "Enable", apart: true, off: busy, act: () => ask({ kind: "enable", names }) });
  } else {
    items.push(
      { icon: Refresh01Icon, label: "Update", apart: true, off: busy, act: () => ask({ kind: "update", names }) },
      { icon: PauseIcon, label: "Disable", off: busy, act: () => ask({ kind: "disable", names }) },
    );
  }
  items.push({ icon: Delete02Icon, label: "Remove", danger: true, keys: "Del", off: busy, act: () => ask({ kind: "remove", names }) });
  return items;
}
