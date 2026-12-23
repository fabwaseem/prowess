// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Alert02Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { useEffect, useMemo, useState } from "react";
import { count, type Mark, type Run } from "../api";
import type { Overview, PluginSigns, Plugins } from "../bindings";
import { AgentPick } from "../parts/AgentPick";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { Notice } from "../parts/Notice";
import { PluginList } from "../parts/PluginList";
import { PluginPanel } from "../parts/PluginPanel";
import { Splitter } from "../parts/Splitter";
import { keyOf, usePluginPlan } from "../usePluginPlan";

interface Props {
  overview: Overview;
  found: Plugins;
  /** Not there until every file was read. */
  allSigns?: PluginSigns[];
  busy: boolean;
  run: Run;
  mark: Mark;
  /** The plugin to start with, by its key. */
  start?: string;
  discover: () => void;
  changed: () => Promise<void>;
}

export function PluginsPage({ overview, found, allSigns, busy, run, mark, start, discover, changed }: Props) {
  const [words, setWords] = useState("");
  const [agent, setAgent] = useState<string>();
  const [selected, setSelected] = useState(start);
  const { ask, nameOf, dialogs } = usePluginPlan({ overview, busy, run, changed });
  const signs = useMemo(() => allSigns && new Map(allSigns.map((plugin) => [keyOf(plugin), plugin.findings])), [allSigns]);
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !document.querySelector("dialog[open]")) setSelected(undefined);
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, []);

  const shown = useMemo(() => {
    const parts = words.toLowerCase().split(/\s+/).filter(Boolean);
    return (found.plugins).filter(
      (plugin) =>
        (!agent || plugin.agent === agent) &&
        parts.every((part) => `${plugin.name} ${plugin.id} ${plugin.description ?? ""}`.toLowerCase().includes(part)),
    );
  }, [found, agent, words]);

  const plugin = found.plugins.find((one) => keyOf(one) === selected);
  const sizes = found.agents
    .map(([id]) => ({ id, name: nameOf(id), size: found.plugins.filter((one) => one.agent === id).length }))
    .filter(({ size }) => size > 0);
  return (
    <div className="split">
      <div className="page library">
        <div className="page-head">
          <div>
            <h1>Plugins</h1>
            <p className="soft">
              {count(found.plugins.length, "plugin")}, {found.plugins.filter((one) => one.enabled).length} turned on
            </p>
          </div>
          <div className="tools">
            <label className="field">
              <Icon of={Search01Icon} size={15} />
              <input
                id="filter"
                type="search"
                aria-label="Search your plugins"
                placeholder="Search"
                value={words}
                onChange={(event) => setWords(event.target.value)}
              />
            </label>
            <button className="primary" onClick={discover}>
              <Icon of={Add01Icon} size={16} />
              Find plugins
            </button>
          </div>
        </div>
        {found.unreadable.length > 0 && (
          <div className="library-note">
            <Notice icon={Alert02Icon} title="Could not be read" lines={found.unreadable} />
          </div>
        )}
        {found.plugins.length === 0 ? (
          <Empty title="Add more than skills">
            <p>
              A plugin brings skills, commands, tools and connectors for one agent, all at once. See what is in it before
              you install it.
            </p>
            <button className="primary" onClick={discover}>
              Find plugins
            </button>
          </Empty>
        ) : (
          <>
            <AgentPick agents={sizes} chosen={agent} choose={setAgent} />
            {shown.length === 0 && <p className="nothing">No plugin matches.</p>}
            <PluginList
              plugins={shown}
              agents={sizes.filter(({ id }) => !agent || id === agent)}
              signs={signs}
              selected={plugin && keyOf(plugin)}
              busy={busy}
              ask={ask}
              show={setSelected}
            />
          </>
        )}
      </div>
      {plugin && (
        <>
          <Splitter />
          <PluginPanel
            key={keyOf(plugin)}
            plugin={plugin}
            agent={nameOf(plugin.agent)}
            findings={signs?.get(keyOf(plugin))}
            busy={busy}
            run={run}
            ask={ask}
            mark={mark}
            close={() => setSelected(undefined)}
          />
        </>
      )}
      {dialogs}
    </div>
  );
}
