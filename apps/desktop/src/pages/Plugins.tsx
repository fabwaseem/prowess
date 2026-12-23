import { Add01Icon, Alert02Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useMemo, useState } from "react";
import { api, count, type Mark, type Run } from "../api";
import type { FindingView, Overview, PluginPlanView, PluginRequest, PluginRow, Plugins } from "../bindings";
import { AgentPick } from "../parts/AgentPick";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { Notice } from "../parts/Notice";
import { PluginFinder } from "../parts/PluginFinder";
import { PluginList } from "../parts/PluginList";
import { PluginPanel } from "../parts/PluginPanel";
import { PluginPlan } from "../parts/PluginPlan";
import { Splitter } from "../parts/Splitter";

export type Chosen = Pick<PluginRow, "agent" | "id">;
export type Ask = (request: PluginRequest) => void;

/** Two agents can have plugins with the same name. */
export const keyOf = ({ agent, id }: Chosen) => `${agent} ${id}`;

interface Props {
  overview: Overview;
  /** Changes when everything is to be read again. */
  reads: number;
  busy: boolean;
  run: Run;
  mark: Mark;
  /** The plugin to start with, by its key. */
  start?: string;
}

const isSwitch = (request: PluginRequest) => request.kind === "enable" || request.kind === "disable";

export function PluginsPage({ overview, reads, busy, run, mark, start }: Props) {
  const [found, setFound] = useState<Plugins>();
  const [signs, setSigns] = useState<ReadonlyMap<string, FindingView[]>>();
  const [finding, setFinding] = useState(false);
  const [words, setWords] = useState("");
  const [agent, setAgent] = useState<string>();
  const [selected, setSelected] = useState(start);
  const [wanted, setWanted] = useState<{ request: PluginRequest; plan: PluginPlanView }>();

  const load = useCallback(async () => setFound(await api.plugins()), []);
  const check = useCallback(async () => {
    const all = await api.pluginSigns();
    setSigns(new Map(all.map((plugin) => [keyOf(plugin), plugin.findings])));
  }, []);
  useEffect(() => {
    // Quiet, because it also follows changes that have just said what they did.
    load().catch((error) => run("Reading the plugins", () => Promise.reject(error)));
    check().catch((error) => run("Checking the plugins", () => Promise.reject(error)));
  }, [run, load, check, reads]);
  // The agent may have changed them meanwhile.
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

  const nameOf = useCallback((id: string) => overview.agents.find((one) => one.id === id)?.name ?? id, [overview.agents]);
  const apply = useCallback(
    async (plan: PluginPlanView, allowCritical: boolean) => {
      try {
        const different = await api.applyPlugin(plan.id, allowCritical);
        if (different.length > 0) {
          const some = different.slice(0, 5).join(", ");
          return await Promise.reject<string>(
            `${plan.name} was installed, but not as you were shown. Different in ${count(different.length, "file")}: ${some}. Look at it before you use it.`,
          );
        }
      } finally {
        await load();
        void check().catch(() => undefined);
      }
      return `Done. ${nameOf(plan.agent)} notices it when it starts again.`;
    },
    [load, check, nameOf],
  );
  const ask: Ask = useCallback(
    (request) =>
      // Turning it off or on again is undone by one more click, so nothing has to be confirmed.
      void run(request.kind === "install" ? "Looking into the plugin" : isSwitch(request) ? "Changing it" : "Working out what would change", async () => {
        const plan = await api.planPlugin(request);
        if (isSwitch(request) && plan.refused.length === 0 && !plan.critical) return apply(plan, false);
        setWanted({ request, plan });
      }),
    [run, apply],
  );
  const confirm = (allowCritical: boolean) => {
    if (!wanted) return;
    const { plan } = wanted;
    setWanted(undefined);
    void run(`Waiting for ${nameOf(plan.agent)}. On a slow connection this takes some minutes`, () => apply(plan, allowCritical));
  };

  const shown = useMemo(() => {
    const parts = words.toLowerCase().split(/\s+/).filter(Boolean);
    return (found?.plugins ?? []).filter(
      (plugin) =>
        (!agent || plugin.agent === agent) &&
        parts.every((part) => `${plugin.name} ${plugin.id} ${plugin.description ?? ""}`.toLowerCase().includes(part)),
    );
  }, [found, agent, words]);
  if (!found) return <p className="nothing">Reading the plugins of your agents…</p>;

  const plugin = found.plugins.find((one) => keyOf(one) === selected);
  const sizes = found.agents
    .map(([id]) => ({ id, name: nameOf(id), size: found.plugins.filter((one) => one.agent === id).length }))
    .filter(({ size }) => size > 0);
  const dialog = wanted && (
    <PluginPlan
      plan={wanted.plan}
      agent={nameOf(wanted.plan.agent)}
      busy={busy}
      inProject={!!overview.project}
      changeReach={(reach) => wanted.request.kind === "install" && ask({ ...wanted.request, reach })}
      openConnectors={() => void run("Opening the page", () => api.openConnectors(wanted.plan.agent))}
      apply={confirm}
      cancel={() => {
        setWanted(undefined);
        void api.discard();
      }}
    />
  );
  if (finding) {
    return (
      <>
        <PluginFinder
          agents={found.agents}
          nameOf={nameOf}
          have={new Set(found.plugins.map(keyOf))}
          busy={busy}
          ask={ask}
          back={() => setFinding(false)}
        />
        {dialog}
      </>
    );
  }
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
            <button className="primary" onClick={() => setFinding(true)}>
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
            <button className="primary" onClick={() => setFinding(true)}>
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
      {dialog}
    </div>
  );
}
