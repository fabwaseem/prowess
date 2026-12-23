// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  ArrowLeft01Icon,
  ArrowRight01Icon,
  Cancel01Icon,
  MinusSignIcon,
  Search01Icon,
  SidebarLeftIcon,
  SquareIcon,
} from "@hugeicons/core-free-icons";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Mark } from "./Glyph";
import { Icon } from "./Icon";

export const MAC = navigator.userAgent.includes("Mac OS");

interface Props {
  sidebar: boolean;
  toggleSidebar: () => void;
  back?: () => void;
  forward?: () => void;
  search: () => void;
}

/** The Mac draws its own window buttons. */
export function TitleBar({ sidebar, toggleSidebar, back, forward, search }: Props) {
  return (
    <header className="titlebar" data-mac={MAC || undefined} data-tauri-drag-region>
      <div className="titlebar-start" data-tauri-drag-region>
        {!MAC && (
          <span className="brand">
            <Mark size={18} />
            Prowess
          </span>
        )}
        <button className="tool" aria-label="Sidebar" title={`Sidebar (${MAC ? "⌘B" : "Ctrl B"})`} aria-pressed={sidebar} onClick={toggleSidebar}>
          <Icon of={SidebarLeftIcon} size={17} />
        </button>
        <button className="tool" aria-label="Back" title="Back (Alt ←)" disabled={!back} onClick={back}>
          <Icon of={ArrowLeft01Icon} size={17} />
        </button>
        <button className="tool" aria-label="Forward" title="Forward (Alt →)" disabled={!forward} onClick={forward}>
          <Icon of={ArrowRight01Icon} size={17} />
        </button>
      </div>
      <button className="jump" onClick={search}>
        <Icon of={Search01Icon} size={14} />
        <span>Find anything, or run a command</span>
        <kbd>{MAC ? "⌘K" : "Ctrl K"}</kbd>
      </button>
      <div className="window-buttons" data-tauri-drag-region>
        {!MAC && (
          <>
            <button aria-label="Minimize" onClick={() => void getCurrentWindow().minimize()}>
              <Icon of={MinusSignIcon} size={14} />
            </button>
            <button aria-label="Maximize" onClick={() => void getCurrentWindow().toggleMaximize()}>
              <Icon of={SquareIcon} size={11} />
            </button>
            <button className="leave" aria-label="Close window" onClick={() => void getCurrentWindow().close()}>
              <Icon of={Cancel01Icon} size={15} />
            </button>
          </>
        )}
      </div>
    </header>
  );
}
