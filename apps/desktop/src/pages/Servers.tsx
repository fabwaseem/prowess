// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Alert02Icon, ArrowTurnBackwardIcon, Delete02Icon, FilePasteIcon, PauseIcon, PlayIcon, Refresh01Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, count, type Mark, type Run } from "../api";
import type { Overview, Relation, ServerRow, Servers } from "../bindings";
import { Bulk, GiveTo } from "../parts/Bulk";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { OwnPick } from "../parts/Labels";
import { Notice } from "../parts/Notice";
import { ServerList } from "../parts/ServerList";
import { ServerPanel } from "../parts/ServerPanel";
import { ServerPaste } from "../parts/ServerPaste";
import { Splitter } from "../parts/Splitter";
import { serverAgents, useServerPlan } from "../useServerPlan";
import { useWanted } from "../useLabels";
import { useChoice } from "../useChoice";
import { useTrials } from "../useTrials";

interface Props {
  overview: Overview;
  found: Servers;
  busy: boolean;
  run: Run;
  relations: Relation[];
  mark: Mark;
  /** The server to start with. */
  start?: string;
  showSkill: (name: string) => void;
  discover: () => void;
  /** Reads everything again: skills may have been removed too. */
  changed: () => Promise<void>;
}

export function ServersPage({ overview, found, busy, run, relations, mark, start, showSkill, discover, changed }: Props) {
  const [selected, setSelected] = useState(start);
  const [pasting, setPasting] = useState(false);
  const [words, setWords] = useState("");
  const own = useWanted((name) => ({ kind: "server", name, agent: null }));
  const parts = words.toLowerCase().split(/\s+/).filter(Boolean);
  const shown = found.servers.filter(({ name, copies }) => {
    const text = `${name} ${copies.map((copy) => copy.what).join(" ")} ${own.words(name)}`.toLowerCase();
    return own.fits(name) && parts.every((part) => text.includes(part));
  });
  const { ask, askAll, choose, dialogs } = useServerPlan({
    overview, servers: found, run, changed,
    done: (plan) => plan.what && setSelected(plan.name),
  });
  const [unchecked, setUnchecked] = useState<string[]>([]);
  const trials = useTrials(run);
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !document.querySelector("dialog[open]")) setSelected(undefined);
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, []);

  const undo = () =>
    void run("Undoing the last change", async () => {
      const what = await api.undoServer();
      await changed();
      return `Undone: ${what}.`;
    });

  const checkUpkeep = () =>
    void run("Asking about the packages", async () => {
      const { checked, neglected, dangerous, failed, others } = await api.checkUpkeep();
      await changed();
      setUnchecked(failed);
      if (dangerous.length > 0) throw `Reported as harmful: ${dangerous.join(", ")}. Remove it now.`;
      if (neglected > 0) return `${count(neglected, "server")} no longer maintained.`;
      if (checked > 0) return `Nothing found against ${count(checked, "server")}.`;
      return others > 0 ? "None of them is a package that can be asked about." : "No server could be checked.";
    });

  const able = new Set(found.agents.map((agent) => agent.id));
  const agents = serverAgents(overview, found);
  const choice = useChoice(shown.map((one) => one.name), selected, setSelected);
  const picked = found.servers.filter((one) => choice.chosen.has(one.name));
  const switches = new Set(found.agents.filter((agent) => agent.canSwitch).map((agent) => agent.id));
  /** For those that have a copy of this kind. */
  const each = (kind: "remove" | "enable" | "disable", fits: (copy: ServerRow["copies"][number]) => boolean) =>
    picked.flatMap(({ name, copies }) => {
      const holders = [...new Set(copies.filter(fits).map((copy) => copy.agent))];
      return holders.length > 0 ? [{ kind, name, agents: holders }] : [];
    });
  const off = each("enable", (copy) => switches.has(copy.agent) && !copy.enabled);
  const on = each("disable", (copy) => switches.has(copy.agent) && copy.enabled);
  const share = (agent: string) =>
    picked.flatMap(({ name, copies }) => {
      const source = copies.find((copy) => copy.understood);
      return source && !copies.some((copy) => copy.agent === agent) ? [{ kind: "share" as const, name, from: source.agent, agents: [agent] }] : [];
    });
  const takers = agents
    .filter((agent) => able.has(agent.id))
    .map((agent) => ({ agent, size: share(agent.id).length }))
    .filter(({ size }) => size > 0);
  const server = found.servers.find((one) => one.name === selected);

  return (
    <div className="split">
      <div className="page library">
        <div className="page-head">
          <div>
            <h1>MCP servers</h1>
            <p className="soft">
              {count(found.servers.length, "server")} {overview.project ? "in this project" : "for your account"}
            </p>
          </div>
          <div className="tools">
            {found.last && (
              <button disabled={busy} title={`Undo: ${found.last}`} onClick={undo}>
                <Icon of={ArrowTurnBackwardIcon} size={15} />
                Undo
              </button>
            )}
            {found.servers.length > 0 && (
              <button disabled={busy} title="Asks npm, PyPI, GitHub and the list of malicious packages at osv.dev" onClick={checkUpkeep}>
                <Icon of={Refresh01Icon} size={15} />
                Check packages
              </button>
            )}
            <button onClick={() => setPasting(true)}>
              <Icon of={FilePasteIcon} size={15} />
              From instructions
            </button>
            <button className="primary" onClick={discover}>
              <Icon of={Add01Icon} size={16} />
              Find servers
            </button>
          </div>
        </div>
        {unchecked.length > 0 && (
          <div className="library-note">
            <Notice icon={Alert02Icon} title="Could not find out whether these are still maintained" lines={unchecked} />
          </div>
        )}
        {found.unreadable.length > 0 && (
          <div className="library-note">
            <Notice icon={Alert02Icon} title="Could not be read, and will not be changed" lines={found.unreadable} />
          </div>
        )}
        {found.servers.length === 0 ? (
          <Empty title="Give your agents tools">
            <p>
              An MCP server lets an agent use something else: your database, a browser, your issue tracker. Add it once
              here, and every agent you choose gets it in its own format.
            </p>
            <button className="primary" onClick={discover}>
              Find servers
            </button>
          </Empty>
        ) : (
          <>
          <div className="agent-pick" role="group" aria-label="Show">
            <label className="field">
              <Icon of={Search01Icon} size={15} />
              <input id="filter" type="search" aria-label="Search your servers" placeholder="Search" value={words} onChange={(event) => setWords(event.target.value)} />
            </label>
            <OwnPick things={found.servers.map(({ name }) => ({ kind: "server", name, agent: null }))} wanted={own.wanted} choose={own.setWanted} />
          </div>
          {shown.length === 0 && <p className="nothing">No server matches.</p>}
          <ServerList
            servers={shown}
            agents={agents}
            able={able}
            selected={server?.name}
            busy={busy}
            ask={ask}
            show={setSelected}
            choice={choice}
          />
          </>
        )}
        <Bulk size={picked.length} what="MCP server" clear={choice.clear}>
          <GiveTo takers={takers} busy={busy} give={(agent) => askAll(share(agent))} />
          {on.length > 0 && (
            <button disabled={busy} onClick={() => askAll(on)}>
              <Icon of={PauseIcon} size={16} />
              Turn off
            </button>
          )}
          {off.length > 0 && (
            <button disabled={busy} onClick={() => askAll(off)}>
              <Icon of={PlayIcon} size={16} />
              Turn on
            </button>
          )}
          <button className="danger" disabled={busy} onClick={() => askAll(each("remove", () => true))}>
            <Icon of={Delete02Icon} size={16} />
            Remove
          </button>
        </Bulk>
      </div>
      {server && (
        <>
          <Splitter />
          <ServerPanel
            run={run}
            changed={changed}
            mark={mark}
            key={server.name}
            server={server}
            agents={agents}
            takers={found.agents}
            busy={busy}
            ask={ask}
            trials={trials}
            relations={relations.filter((one) => one.server === server.name && !one.missing)}
            showSkill={showSkill}
            close={() => setSelected(undefined)}
          />
        </>
      )}
      {pasting && <ServerPaste busy={busy} run={run} choose={choose} close={() => setPasting(false)} />}
      {dialogs}
      {trials.dialog}
    </div>
  );
}
