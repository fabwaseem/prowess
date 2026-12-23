import { Alert02Icon, FileEditIcon, LibraryIcon, PackageReceiveIcon, PauseIcon, Refresh01Icon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import type { ReactNode } from "react";
import type { Overview } from "../bindings";
import { type Filter, FILTERS, type Test } from "../place";
import { AgentIcon, Icon } from "./Icon";

const ICONS: Record<keyof typeof FILTERS, IconSvgElement> = {
  all: LibraryIcon,
  updates: Refresh01Icon,
  risky: Alert02Icon,
  changed: FileEditIcon,
  disabled: PauseIcon,
  foreign: PackageReceiveIcon,
};

interface Props {
  overview: Overview;
  filter: Filter;
  test: Test;
  choose: (filter: Filter) => void;
}

/** Which of the skills are listed: by their state, or by who can use them. */
export function SkillFilters({ overview, filter, test, choose }: Props) {
  const button = (id: Filter, name: string, icon: ReactNode) => {
    const many = overview.skills.filter((skill) => test(skill, id)).length;
    if (many === 0 && id !== filter && id !== "all") return null;
    return (
      <button key={id} aria-pressed={filter === id} data-warn={id === "risky" || undefined} onClick={() => choose(id)}>
        {icon}
        {name} <small>{many.toLocaleString()}</small>
      </button>
    );
  };
  return (
    <div className="agent-pick" role="group" aria-label="Show">
      {(Object.keys(FILTERS) as (keyof typeof FILTERS)[]).map((id) => button(id, FILTERS[id], <Icon of={ICONS[id]} size={15} />))}
      {overview.agents.filter((agent) => agent.found).map((agent) => button(`agent:${agent.id}`, agent.name, <AgentIcon id={agent.id} size={15} />))}
    </div>
  );
}
