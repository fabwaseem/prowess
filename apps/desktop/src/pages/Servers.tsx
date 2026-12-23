import { Add01Icon, Alert02Icon, ArrowTurnBackwardIcon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useState } from "react";
import { api, count, type Mark, type Run } from "../api";
import type { Overview, Relation, ServerPlanView, ServerRequest, Servers as Found } from "../bindings";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { Notice } from "../parts/Notice";
import { ServerFinder } from "../parts/ServerFinder";
import { ServerForm, type Wanted } from "../parts/ServerForm";
import { ServerList } from "../parts/ServerList";
import { ServerPanel } from "../parts/ServerPanel";
import { ServerPlan } from "../parts/ServerPlan";
import { Splitter } from "../parts/Splitter";

interface Props {
  overview: Overview;
  /** Changes when everything is to be read again. */
  reads: number;
  busy: boolean;
  run: Run;
  relations: Relation[];
  mark: Mark;
  /** Where to start: at one server, or at the search for one. */
  start?: Start;
  showSkill: (name: string) => void;
  /** Skills were removed too. */
  changed: () => Promise<void>;
}

export interface Start {
  name: string;
  find: boolean;
}

export type Ask = (request: ServerRequest) => void;

export function Servers({ overview, reads, busy, run, relations, mark, start, showSkill, changed }: Props) {
  const [found, setFound] = useState<Found>();
  const [adding, setAdding] = useState(!!start?.find);
  const [wanted, setWanted] = useState<Wanted>();
  const [plan, setPlan] = useState<ServerPlanView>();
  const [selected, setSelected] = useState<string | undefined>(start?.find ? undefined : start?.name);

  const load = useCallback(async () => setFound(await api.servers()), []);
  useEffect(() => {
    // Quiet, because it also follows changes that have just said what they did.
    load().catch((error) => run("Reading the servers", () => Promise.reject(error)));
  }, [run, load, reads]);
  // An agent may have changed its file meanwhile.
  useEffect(() => {
    const look = () => {
      if (!document.querySelector("dialog[open]")) void load().catch(() => undefined);
    };
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, [load]);
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !document.querySelector("dialog[open]")) setSelected(undefined);
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, []);

  const ask: Ask = useCallback(
    (request) => void run("Working out what would change", async () => setPlan(await api.planServer(request))),
    [run],
  );
  const apply = (allowCritical: boolean, also: string[]) =>
    void run("Making the changes", async () => {
      if (!plan) return;
      setPlan(undefined);
      try {
        await api.applyServer(plan.id, allowCritical, also);
      } finally {
        await load();
        await changed();
      }
      setAdding(false);
      if (plan.what) setSelected(plan.name);
      return "Done. Agents notice it when they start again.";
    });
  const cancel = () => {
    setPlan(undefined);
    void api.discard();
  };
  const undo = () =>
    void run("Undoing the last change", async () => {
      const what = await api.undoServer();
      await load();
      return `Undone: ${what}.`;
    });

  if (!found) return null;
  // Those on this computer that can have servers here, and any that has one anyway.
  const holders = new Set(found.servers.flatMap((server) => server.copies.map((copy) => copy.agent)));
  const able = new Set(found.agents.map((agent) => agent.id));
  const agents = overview.agents.filter((agent) => holders.has(agent.id) || (agent.found && able.has(agent.id)));
  const server = found.servers.find((one) => one.name === selected);

  const dialogs = (
    <>
      {wanted && (
        <ServerForm
          wanted={wanted}
          agents={agents.filter((agent) => able.has(agent.id))}
          start={overview.defaultAgents}
          plan={ask}
          close={() => setWanted(undefined)}
        />
      )}
      {plan && <ServerPlan plan={plan} agents={overview.agents} apply={apply} cancel={cancel} />}
    </>
  );
  if (adding) {
    return (
      <>
        <ServerFinder busy={busy} run={run} choose={setWanted} back={() => setAdding(false)} known={found.servers} start={start?.find ? start.name : ""} />
        {dialogs}
      </>
    );
  }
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
            <button className="primary" onClick={() => setAdding(true)}>
              <Icon of={Add01Icon} size={16} />
              Add a server
            </button>
          </div>
        </div>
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
            <button className="primary" onClick={() => setAdding(true)}>
              Find a server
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
            relations={relations.filter((one) => one.server === server.name && !one.missing)}
            showSkill={showSkill}
            close={() => setSelected(undefined)}
          />
        </>
      )}
      {dialogs}
    </div>
  );
}
