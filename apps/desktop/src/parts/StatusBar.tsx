// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, CheckmarkCircle02Icon, ShieldCheckIcon, SparklesIcon } from "@hugeicons/core-free-icons";
import { count } from "../api";
import type { Overview } from "../bindings";
import { Icon } from "./Icon";

interface Props {
  overview?: Overview;
  /** How many MCP servers and plugins there are, once that is known. */
  servers?: number;
  plugins?: number;
  /** How many things have serious danger signs, once everything was checked. */
  risky?: number;
  busy?: string;
  /** Ends what is being done, if that is possible. */
  stop?: () => void;
  showSafety: () => void;
  /** The version of Prowess that waits to be installed. */
  newVersion?: string;
  showNew: () => void;
}

export function StatusBar({ overview, servers, plugins, risky, busy, stop, showSafety, newVersion, showNew }: Props) {
  return (
    <footer className="statusbar">
      {overview && (
        <>
          <span className="where">{overview.project ?? "All my projects"}</span>
          <span>{count(overview.skills.length, "skill")}</span>
          {servers !== undefined && <span>{count(servers, "MCP server")}</span>}
          {plugins !== undefined && <span>{count(plugins, "plugin")}</span>}
          {risky === undefined ? (
            <span>Checking for danger signs</span>
          ) : (
            <button data-warn={risky > 0 || undefined} onClick={showSafety}>
              <Icon of={risky > 0 ? Alert02Icon : ShieldCheckIcon} size={13} />
              {risky > 0 ? `${risky.toLocaleString()} with serious danger signs` : "No serious danger signs"}
            </button>
          )}
        </>
      )}
      {newVersion && (
        <button className="new-version" onClick={showNew}>
          <Icon of={SparklesIcon} size={13} />
          Prowess {newVersion} is ready
        </button>
      )}
      <span className="doing" role="status">
        {busy ? <i className="spinner" /> : <Icon of={CheckmarkCircle02Icon} size={13} />}
        {busy ? `${busy}…` : "Ready"}
      </span>
      {busy && stop && (
        <button className="stop" onClick={stop}>
          Stop
        </button>
      )}
    </footer>
  );
}
