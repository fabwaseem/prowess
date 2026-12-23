// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Alert02Icon, ArrowTurnBackwardIcon, FilePasteIcon, Refresh01Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, count, type Mark, type Run } from "../api";
import type { Overview, Relation, Servers } from "../bindings";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { Notice } from "../parts/Notice";
import { ServerList } from "../parts/ServerList";
import { ServerPanel } from "../parts/ServerPanel";
import { ServerPaste } from "../parts/ServerPaste";
import { Splitter } from "../parts/Splitter";
import { serverAgents, useServerPlan } from "../useServerPlan";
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
  const { ask, choose, dialogs } = useServerPlan({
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
      const { checked, neglected, failed, others } = await api.checkUpkeep();
      await changed();
      setUnchecked(failed);
      if (neglected > 0) return `${count(neglected, "server")} no longer maintained.`;
      if (checked > 0) return `Nothing found against ${count(checked, "server")}.`;
      return others > 0 ? "None of them is a package that can be asked about." : "No server could be checked.";
    });

  const able = new Set(found.agents.map((agent) => agent.id));
  const agents = serverAgents(overview, found);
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
              <button disabled={busy} title="Asks npm, PyPI and GitHub about their packages" onClick={checkUpkeep}>
                <Icon of={Refresh01Icon} size={15} />
                Still maintained?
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
          <ServerList
            servers={found.servers}
            agents={agents}
            able={able}
            selected={server?.name}
            busy={busy}
            ask={ask}
            show={setSelected}
          />
        )}
      </div>
      {server && (
        <>
          <Splitter />
          <ServerPanel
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
