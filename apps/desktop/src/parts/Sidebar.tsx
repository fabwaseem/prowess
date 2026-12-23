import {
  Alert02Icon,
  Clock04Icon,
  CompassIcon,
  FileEditIcon,
  FileValidationIcon,
  LibraryIcon,
  PackageReceiveIcon,
  PauseIcon,
  PuzzleIcon,
  Pulse01Icon,
  Refresh01Icon,
  Plug01Icon,
  Robot01Icon,
  Settings02Icon,
  Shield01Icon,
} from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import type { ReactNode } from "react";
import type { Overview } from "../bindings";
import { type Filter, FILTERS, type Page, type Place, type Test } from "../place";
import { AgentIcon, Icon } from "./Icon";
import { Places, type PlacesProps } from "./Places";

export const PAGE_ICONS: Record<Page, IconSvgElement> = {
  Skills: LibraryIcon,
  Discover: CompassIcon,
  "MCP servers": Plug01Icon,
  Plugins: PuzzleIcon,
  Project: FileValidationIcon,
  Safety: Shield01Icon,
  Health: Pulse01Icon,
  History: Clock04Icon,
  Agents: Robot01Icon,
  Settings: Settings02Icon,
};

export const pagesFor = (project: boolean) =>
  (Object.keys(PAGE_ICONS) as Page[]).filter((page) => project || page !== "Project");

const FILTER_ICONS: Record<keyof typeof FILTERS, IconSvgElement> = {
  all: LibraryIcon,
  updates: Refresh01Icon,
  risky: Alert02Icon,
  changed: FileEditIcon,
  disabled: PauseIcon,
  foreign: PackageReceiveIcon,
};

interface Props extends Omit<PlacesProps, "project"> {
  place: Place;
  go: (place: Place) => void;
  overview?: Overview;
  test: Test;
}

export function Sidebar({ place, go, overview, test, ...places }: Props) {
  const skills = overview?.skills ?? [];
  const many = (filter: Filter) => skills.filter((skill) => test(skill, filter)).length;
  const filter = (id: Filter, name: string, icon: ReactNode) => {
    const here = place.page === "Skills" && place.filter === id;
    const tally = many(id);
    if (tally === 0 && !here && id !== "all" && !id.startsWith("agent:")) return null;
    return (
      <Item key={id} name={name} icon={icon} tally={tally} here={here} warn={id === "risky"} go={() => go({ page: "Skills", filter: id })} />
    );
  };
  const page = (name: Page) => (
    <Item key={name} name={name} icon={<Icon of={PAGE_ICONS[name]} size={17} />} here={place.page === name} go={() => go({ page: name, filter: "all" })} />
  );
  return (
    <aside className="sidebar">
      <Places project={overview?.project} {...places} />
      <nav aria-label="Sidebar">
        <ul>
          {(Object.keys(FILTERS) as (keyof typeof FILTERS)[]).map((id) =>
            filter(id, FILTERS[id], <Icon of={FILTER_ICONS[id]} size={17} />),
          )}
          {page("Discover")}
        </ul>
        <h2>Tools</h2>
        <ul>
          {page("MCP servers")}
          {page("Plugins")}
        </ul>
        <h2>By agent</h2>
        <ul>
          {overview?.agents
            .filter((agent) => agent.found)
            .map((agent) => filter(`agent:${agent.id}`, agent.name, <AgentIcon id={agent.id} size={17} />))}
        </ul>
        <h2>Manage</h2>
        <ul>{pagesFor(!!overview?.project).slice(4, -1).map(page)}</ul>
        <ul className="last">{page("Settings")}</ul>
      </nav>
    </aside>
  );
}

interface ItemProps {
  name: string;
  icon: ReactNode;
  tally?: number;
  here: boolean;
  warn?: boolean;
  go: () => void;
}

function Item({ name, icon, tally, here, warn, go }: ItemProps) {
  return (
    <li>
      <button aria-current={here ? "page" : undefined} onClick={go}>
        {icon}
        <span>{name}</span>
        {tally !== undefined && (
          <span className="tally" data-warn={warn || undefined}>
            {tally.toLocaleString()}
          </span>
        )}
      </button>
    </li>
  );
}
