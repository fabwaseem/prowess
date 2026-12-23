// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect } from "react";
import { version } from "../package.json";
import type { Overview, Plugins, PluginSigns, Relation, Scanned, Servers } from "./bindings";
import type { Checked } from "./pages/Health";

/** What the window shows, as far as it takes time to find out. */
export interface Shown {
  overview?: Overview;
  servers?: Servers;
  plugins?: Plugins;
  signs?: PluginSigns[];
  scan?: Scanned[];
  relations?: Relation[];
  health?: Checked;
}

const KEY = "shown";
/** It changes a few times in a row after each start. */
const REST = 800;

/** What was there when the window was closed, to show until everything was looked at again. */
export function recall(): Shown {
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "null");
    // The parts of it change with the version.
    return kept?.version === version ? kept.shown : {};
  } catch {
    return {};
  }
}

/** Keeps it for the next start, which is never in a project. */
export function useRemember({ overview, servers, plugins, signs, scan, relations, health }: Shown) {
  useEffect(() => {
    if (!overview || overview.project) return;
    const timer = setTimeout(() => {
      const shown: Shown = { overview, servers, plugins, signs, scan, relations, health };
      try {
        localStorage.setItem(KEY, JSON.stringify({ version, shown }));
      } catch {
        // More than fits. An old one would be worse than none.
        localStorage.removeItem(KEY);
      }
    }, REST);
    return () => clearTimeout(timer);
  }, [overview, servers, plugins, signs, scan, relations, health]);
}
