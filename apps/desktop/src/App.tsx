import { Alert02Icon, Cancel01Icon, CheckmarkCircle02Icon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useState } from "react";
import { api, count, type Run } from "./api";
import type { Overview, PlanView, Request, Update } from "./bindings";
import { Agents } from "./pages/Agents";
import { Discover } from "./pages/Discover";
import { HealthPage } from "./pages/Health";
import { History } from "./pages/History";
import { Installed } from "./pages/Installed";
import { Settings } from "./pages/Settings";
import { Icon } from "./parts/Icon";
import { Palette } from "./parts/Palette";
import { PlanReview } from "./parts/PlanReview";
import { type Page, Sidebar } from "./parts/Sidebar";
import { SkillPanel } from "./parts/SkillPanel";
import { TitleBar } from "./parts/TitleBar";

const READ_TIME = 6000;

export function App() {
  const [page, setPage] = useState<Page>("Installed");
  const [overview, setOverview] = useState<Overview>();
  const [updates, setUpdates] = useState<ReadonlyMap<string, Update>>();
  const [selected, setSelected] = useState<string>();
  const [plan, setPlan] = useState<PlanView>();
  const [palette, setPalette] = useState(false);
  const [busy, setBusy] = useState<string>();
  const [message, setMessage] = useState<{ text: string; bad: boolean }>();

  const run: Run = useCallback(async (doing, work) => {
    setBusy(doing);
    setMessage(undefined);
    try {
      const done = await work();
      if (done) setMessage({ text: done, bad: false });
    } catch (error) {
      setMessage({ text: String(error), bad: true });
    } finally {
      setBusy(undefined);
    }
  }, []);

  const reload = useCallback(async () => setOverview(await api.overview()), []);

  useEffect(() => {
    void run("Reading your skills", reload);
  }, [run, reload]);

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        if (!document.querySelector("dialog[open]")) setPalette(true);
      }
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, []);

  // Good news goes by itself; a problem stays until it is read.
  useEffect(() => {
    if (!message || message.bad) return;
    const timer = setTimeout(() => setMessage(undefined), READ_TIME);
    return () => clearTimeout(timer);
  }, [message]);

  const ask = (wanted: Request) =>
    void run("Working out what would change", async () => {
      const found = await api.plan(wanted);
      if (found.items.length === 0 && found.skipped.length === 0) return "Nothing to change.";
      setPlan(found);
    });

  const apply = (allowCritical: boolean) =>
    void run("Making the changes", async () => {
      if (!plan) return;
      setPlan(undefined);
      try {
        await api.apply(plan.id, allowCritical);
        const done = new Set(plan.items.map((item) => item.name));
        setUpdates((before) => before && new Map([...before].filter(([name]) => !done.has(name))));
      } finally {
        await reload();
      }
      return "Done. You can undo this under History.";
    });

  const cancel = () => {
    setPlan(undefined);
    void api.discard();
  };

  const move = (doing: string, work: () => Promise<boolean | void>) =>
    void run(doing, async () => {
      if ((await work()) === false) return;
      setUpdates(undefined);
      setSelected(undefined);
      await reload();
    });

  const checkUpdates = () =>
    void run("Asking the sources what is new", async () => {
      const found = await api.updates();
      setUpdates(new Map(found.map((update) => [update.name, update])));
      const ready = found.filter((update) => update.ready).length;
      return ready > 0 ? `${count(ready, "update")} ready.` : "No updates to install.";
    });

  const chooseAgents = (ids: string[]) =>
    void run("Saving", async () => {
      await api.chooseAgents(ids);
      await reload();
    });

  const show = useCallback((name: string) => {
    setPage("Installed");
    setSelected(name);
  }, []);

  const skill = overview?.skills.find((one) => one.name === selected);
  return (
    <div className="shell">
      <Sidebar
        page={page}
        go={setPage}
        overview={overview}
        busy={!!busy}
        openProject={() => move("Opening the project", api.chooseProject)}
        closeProject={() => move("Reading your skills", api.closeProject)}
      />
      <div className="stage">
        <TitleBar busy={busy} search={() => setPalette(true)} />
        <div className="content">
          <main>
            {overview && page === "Installed" && (
              <Installed
                overview={overview}
                updates={updates}
                selected={skill?.name}
                busy={!!busy}
                ask={ask}
                show={show}
                checkUpdates={checkUpdates}
                discover={() => setPage("Discover")}
              />
            )}
            {overview && page === "Discover" && (
              <Discover key={overview.project} overview={overview} busy={!!busy} run={run} ask={ask} />
            )}
            {overview && page === "Agents" && <Agents overview={overview} busy={!!busy} choose={chooseAgents} />}
            {page === "Health" && <HealthPage key={overview?.project} run={run} busy={!!busy} />}
            {overview && page === "History" && (
              <History changes={overview.history} busy={!!busy} undo={() => ask({ kind: "undo" })} />
            )}
            {page === "Settings" && <Settings />}
          </main>
          {overview && skill && page === "Installed" && (
            <SkillPanel
              key={skill.name}
              skill={skill}
              agents={overview.agents}
              update={updates?.get(skill.name)}
              busy={!!busy}
              ask={ask}
              close={() => setSelected(undefined)}
            />
          )}
        </div>
        <div className="toasts" role="status">
          {busy ? (
            <div className="toast">
              <span className="spinner" />
              {busy}…
            </div>
          ) : (
            message && (
              <div className="toast" data-bad={message.bad || undefined}>
                <Icon of={message.bad ? Alert02Icon : CheckmarkCircle02Icon} />
                <span>{message.text}</span>
                <button className="square" aria-label="Dismiss" onClick={() => setMessage(undefined)}>
                  <Icon of={Cancel01Icon} size={15} />
                </button>
              </div>
            )
          )}
        </div>
      </div>
      {plan && <PlanReview plan={plan} agents={overview?.agents ?? []} apply={apply} cancel={cancel} />}
      {palette && (
        <Palette skills={overview?.skills ?? []} go={setPage} show={show} close={() => setPalette(false)} />
      )}
    </div>
  );
}
