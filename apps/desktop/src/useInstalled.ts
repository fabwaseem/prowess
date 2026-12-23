// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useCallback, useEffect, useMemo, useState } from "react";
import { api, isSerious } from "./api";
import type { FindingView, PluginSigns, Scanned, ServerRow, Servers } from "./bindings";
import type { Shown } from "./remembered";

/** What is wrong with a server, for all the agents that have it. */
export function serverFindings(server: ServerRow): FindingView[] {
  const all = server.copies.filter((copy) => copy.enabled).flatMap((copy) => copy.findings);
  return [...new Map(all.map((finding) => [finding.id ?? finding.title + finding.advice, finding])).values()];
}

/** The MCP servers and plugins of all agents. Everything about skills is in the overview. */
export function useInstalled(reads: number, say: (text: string, bad: boolean) => void, last: Shown) {
  const [servers, setServers] = useState(last.servers);
  const [plugins, setPlugins] = useState(last.plugins);
  const [signs, setSigns] = useState(last.signs);
  /** Why something is not there. */
  const [failed, setFailed] = useState<{ servers?: string; signs?: string }>({});

  const readServers = useCallback(async () => {
    try {
      setServers(await api.servers());
      setFailed((before) => ({ ...before, servers: undefined }));
    } catch (error) {
      setFailed((before) => ({ ...before, servers: String(error) }));
      say(`Could not read the MCP servers: ${error}`, true);
    }
  }, [say]);
  const readPlugins = useCallback(async () => {
    try {
      setPlugins(await api.plugins());
    } catch (error) {
      say(`Could not read the plugins: ${error}`, true);
    }
  }, [say]);
  /** Reads every file of every plugin, so nothing waits for it. */
  const readSigns = useCallback(async () => {
    try {
      setSigns(await api.pluginSigns());
      setFailed((before) => ({ ...before, signs: undefined }));
    } catch (error) {
      setFailed((before) => ({ ...before, signs: String(error) }));
    }
  }, []);
  const pluginsChanged = useCallback(async () => {
    await readPlugins();
    void readSigns();
  }, [readPlugins, readSigns]);

  useEffect(() => {
    if (reads === 0) return;
    void readServers();
    void pluginsChanged();
  }, [reads, readServers, pluginsChanged]);
  // An agent may have changed something meanwhile.
  useEffect(() => {
    const look = () => {
      if (document.querySelector("dialog[open]")) return;
      void readServers();
      void readPlugins();
    };
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, [readServers, readPlugins]);
  return { servers, plugins, signs, failed, readServers, pluginsChanged };
}

/** How many of each have serious danger signs that nobody has marked as safe. */
export function useRisky(scan: ReadonlyMap<string, Scanned> | undefined, servers: Servers | undefined, signs: PluginSigns[] | undefined) {
  return useMemo(() => {
    const many = (all: FindingView[][]) => all.filter((findings) => findings.some(isSerious)).length;
    return {
      skills: many([...(scan?.values() ?? [])].map((skill) => skill.findings)),
      servers: many((servers?.servers ?? []).map(serverFindings)),
      plugins: many((signs ?? []).filter((plugin) => plugin.enabled).map((plugin) => plugin.findings)),
    };
  }, [scan, servers, signs]);
}
export type Risky = ReturnType<typeof useRisky>;
