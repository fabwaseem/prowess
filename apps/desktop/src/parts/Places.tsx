// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Cancel01Icon,
  Folder01Icon,
  FolderAddIcon,
  FolderOpenIcon,
  Globe02Icon,
  Tick02Icon,
  UnfoldMoreIcon,
} from "@hugeicons/core-free-icons";
import { useEffect, useRef, useState } from "react";
import { api, folderName } from "../api";
import { Icon } from "./Icon";

export interface PlacesProps {
  project?: string | null;
  busy: boolean;
  openProject: () => void;
  openRecent: (path: string) => void;
  closeProject: () => void;
}

/** Whose things are shown: everywhere, or in one project. */
export function Places({ project, busy, openProject, openRecent, closeProject }: PlacesProps) {
  const [recent, setRecent] = useState<string[]>();
  const box = useRef<HTMLDivElement>(null);
  const open = !!recent;
  // Not on blur: where a click gives a button no focus, the menu would be gone
  // before the click arrives.
  useEffect(() => {
    if (!open) return;
    const leave = (event: Event) => {
      if (event.target instanceof Node && !box.current?.contains(event.target)) setRecent(undefined);
    };
    document.addEventListener("pointerdown", leave);
    document.addEventListener("focusin", leave);
    return () => {
      document.removeEventListener("pointerdown", leave);
      document.removeEventListener("focusin", leave);
    };
  }, [open]);
  const toggle = () => {
    if (recent) setRecent(undefined);
    else api.recent().then(setRecent, () => setRecent([]));
  };
  const pick = (action: () => void) => () => {
    setRecent(undefined);
    action();
  };
  return (
    <div className="places" ref={box} onKeyDown={(event) => event.key === "Escape" && setRecent(undefined)}>
      <button className="place" aria-expanded={open} disabled={busy} title={project ?? undefined} onClick={toggle}>
        <Icon of={project ? FolderOpenIcon : Globe02Icon} size={17} />
        <span>
          {project ? folderName(project) : "All my projects"}
        </span>
        <Icon of={UnfoldMoreIcon} size={15} />
      </button>
      {recent && (
        <div className="place-menu">
          <button onClick={pick(() => project && closeProject())}>
            <Icon of={Globe02Icon} size={16} />
            <span>All my projects</span>
            {!project && <Icon of={Tick02Icon} size={15} />}
          </button>
          {recent.map((path) => (
            <button key={path} title={path} onClick={pick(() => path !== project && openRecent(path))}>
              <Icon of={Folder01Icon} size={16} />
              <span>{folderName(path)}</span>
              {path === project && <Icon of={Tick02Icon} size={15} />}
            </button>
          ))}
          <button className="place-new" onClick={pick(openProject)}>
            <Icon of={FolderAddIcon} size={16} />
            <span>Open a project folder</span>
          </button>
          {project && (
            <button onClick={pick(closeProject)}>
              <Icon of={Cancel01Icon} size={16} />
              <span>Close this project</span>
            </button>
          )}
        </div>
      )}
    </div>
  );
}
