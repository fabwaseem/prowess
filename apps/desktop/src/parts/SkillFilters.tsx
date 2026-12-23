// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, FileEditIcon, LibraryIcon, PackageReceiveIcon, PauseIcon, Refresh01Icon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { takesSkills } from "../api";
import type { ReactNode } from "react";
import type { Overview } from "../bindings";
import { type Filter, FILTERS, type Test } from "../place";
import { AgentDrop, FEW } from "./AgentDrop";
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
  /** More to choose by. */
  children: ReactNode;
}

/** Which of the skills are listed: by their state, or by who can use them. */
export function SkillFilters({ overview, filter, test, choose, children }: Props) {
  const agents = overview.agents.filter((agent) => agent.found && takesSkills(agent));
  const having = (id: Filter) => overview.skills.filter((skill) => test(skill, id)).length;
  const button = (id: Filter, name: string, icon: ReactNode) => {
    const many = having(id);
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
      {agents.length > FEW ? (
        <AgentDrop
          agents={agents.map(({ id, name }) => ({ id, name, size: having(`agent:${id}`) }))}
          chosen={filter.startsWith("agent:") ? filter.slice("agent:".length) : undefined}
          choose={(id) => choose(id ? `agent:${id}` : "all")}
        />
      ) : (
        agents.map(({ id, name }) => button(`agent:${id}`, name, <AgentIcon id={id} size={15} />))
      )}
      {children}
    </div>
  );
}
