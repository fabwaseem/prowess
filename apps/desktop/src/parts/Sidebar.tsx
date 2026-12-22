import {
  ArrowRight01Icon,
  Cancel01Icon,
  Clock04Icon,
  CompassIcon,
  FolderOpenIcon,
  Globe02Icon,
  LibraryIcon,
  Pulse01Icon,
  Robot01Icon,
  Settings02Icon,
} from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { folderName } from "../api";
import type { Overview } from "../bindings";
import { Mark } from "./Glyph";
import { Icon } from "./Icon";

export const PAGES = ["Installed", "Discover", "Agents", "Health", "History", "Settings"] as const;
export type Page = (typeof PAGES)[number];

export const PAGE_ICONS: Record<Page, IconSvgElement> = {
  Installed: LibraryIcon,
  Discover: CompassIcon,
  Agents: Robot01Icon,
  Health: Pulse01Icon,
  History: Clock04Icon,
  Settings: Settings02Icon,
};

interface Props {
  page: Page;
  go: (page: Page) => void;
  overview?: Overview;
  busy: boolean;
  openProject: () => void;
  closeProject: () => void;
}

export function Sidebar({ page, go, overview, busy, openProject, closeProject }: Props) {
  const project = overview?.project;
  const counts: Partial<Record<Page, number>> = {
    Installed: overview?.skills.length,
    Agents: overview?.agents.filter((agent) => agent.found).length,
  };
  return (
    <aside className="sidebar">
      <div className="brand" data-tauri-drag-region>
        <Mark />
        Prowess
      </div>

      <div className="scope">
        <button className="scope-main" disabled={busy} title={project ?? undefined} onClick={openProject}>
          <Icon of={project ? FolderOpenIcon : Globe02Icon} size={20} />
          <span>
            <b>{project ? folderName(project) : "All my projects"}</b>
            <small>{project ? "Change project" : "Open one project"}</small>
          </span>
          <Icon of={ArrowRight01Icon} size={16} />
        </button>
        {project && (
          <button className="scope-close" disabled={busy} onClick={closeProject}>
            <Icon of={Cancel01Icon} size={14} />
            Close project
          </button>
        )}
      </div>

      <nav aria-label="Pages">
        {PAGES.map((name) => (
          <button key={name} aria-current={page === name ? "page" : undefined} onClick={() => go(name)}>
            <Icon of={PAGE_ICONS[name]} size={20} />
            <span>{name}</span>
            {!!counts[name] && <span className="tally">{counts[name].toLocaleString()}</span>}
          </button>
        ))}
      </nav>
    </aside>
  );
}
