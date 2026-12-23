// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  ChartRingIcon,
  Clock04Icon,
  File02Icon,
  FileValidationIcon,
  Home01Icon,
  Layers01Icon,
  LibraryIcon,
  Plug01Icon,
  Pulse01Icon,
  PuzzleIcon,
  Robot01Icon,
  Settings02Icon,
  Shield01Icon,
} from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import type { Page, Place } from "../place";
import { Icon } from "./Icon";
import { Places, type PlacesProps } from "./Places";

export const PAGE_ICONS: Record<Page, IconSvgElement> = {
  Home: Home01Icon,
  Skills: LibraryIcon,
  "MCP servers": Plug01Icon,
  Plugins: PuzzleIcon,
  "Discover skills": LibraryIcon,
  "Discover MCP servers": Plug01Icon,
  "Discover plugins": PuzzleIcon,
  Instructions: File02Icon,
  Sets: Layers01Icon,
  Agents: Robot01Icon,
  Project: FileValidationIcon,
  Context: ChartRingIcon,
  Safety: Shield01Icon,
  Health: Pulse01Icon,
  History: Clock04Icon,
  Settings: Settings02Icon,
};

/** Without a heading they stand alone. The names under a heading leave out what it says. */
const GROUPS: { heading?: string; pages: Partial<Record<Page, string>> }[] = [
  { pages: { Home: "Home" } },
  { heading: "Installed", pages: { Skills: "Skills", "MCP servers": "MCP servers", Plugins: "Plugins" } },
  {
    heading: "Discover",
    pages: { "Discover skills": "Skills", "Discover MCP servers": "MCP servers", "Discover plugins": "Plugins" },
  },
  {
    heading: "Manage",
    pages: { Agents: "Agents", Instructions: "Instructions", Sets: "Sets", Project: "Project", Context: "Context", Safety: "Safety", Health: "Health", History: "History" },
  },
];

export const pagesFor = (project: boolean) =>
  (Object.keys(PAGE_ICONS) as Page[]).filter((page) => project || page !== "Project");

interface Props extends PlacesProps {
  place: Place;
  go: (page: Page) => void;
  /** How many there are of what a page lists. */
  tallies: Partial<Record<Page, number>>;
  /** Serious danger signs that nobody has looked at. */
  risky: number;
}

export function Sidebar({ place, go, tallies, risky, ...places }: Props) {
  const item = (page: Page, name: string, heading?: string) => {
    const here = place.page === page;
    const tally = page === "Safety" ? risky || undefined : tallies[page];
    return (
      <li key={page}>
        <button aria-label={heading === "Discover" ? page : undefined} aria-current={here ? "page" : undefined} onClick={() => go(page)}>
          <Icon of={PAGE_ICONS[page]} size={17} />
          <span>{name}</span>
          {tally !== undefined && (
            <span className="tally" data-warn={page === "Safety" || undefined}>
              {tally.toLocaleString()}
            </span>
          )}
        </button>
      </li>
    );
  };
  return (
    <aside className="sidebar">
      <Places {...places} />
      <nav aria-label="Sidebar">
        {GROUPS.map(({ heading, pages }) => (
          <section key={heading ?? "start"}>
            {heading && <h2>{heading}</h2>}
            <ul>
              {(Object.entries(pages) as [Page, string][])
                .filter(([page]) => page !== "Project" || places.project)
                .map(([page, name]) => item(page, name, heading))}
            </ul>
          </section>
        ))}
        <ul className="last">{item("Settings", "Settings")}</ul>
      </nav>
    </aside>
  );
}
