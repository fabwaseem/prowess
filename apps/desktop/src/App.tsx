import { useCallback, useEffect, useState } from "react";
import { api } from "./api";
import type { Overview, PlanView, Request } from "./bindings";
import { Discover } from "./Discover";
import { HealthPage } from "./HealthPage";
import { History } from "./History";
import { Installed } from "./Installed";
import { PlanReview } from "./PlanReview";

const PAGES = ["Installed", "Discover", "Health", "History"] as const;
type Page = (typeof PAGES)[number];

export function App() {
  const [page, setPage] = useState<Page>("Installed");
  const [overview, setOverview] = useState<Overview>();
  const [plan, setPlan] = useState<PlanView>();
  const [busy, setBusy] = useState<string>();
  const [message, setMessage] = useState<{ text: string; bad: boolean }>();

  /** Runs one thing at a time and shows what went wrong, if anything. */
  const run = useCallback(async (doing: string, work: () => Promise<string | void>) => {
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

  const request = (wanted: Request) =>
    run("Working out what would change", async () => {
      const found = await api.plan(wanted);
      if (found.items.length === 0 && found.skipped.length === 0) return "Nothing to change.";
      setPlan(found);
    });

  const apply = (allowCritical: boolean) =>
    run("Making the changes", async () => {
      if (!plan) return;
      setPlan(undefined);
      try {
        await api.apply(plan.id, allowCritical);
      } finally {
        await reload();
      }
      return "Done. You can undo this under History.";
    });

  const cancel = () => {
    setPlan(undefined);
    void api.discard();
  };

  const openProject = () =>
    run("Opening the project", async () => {
      if (await api.chooseProject()) await reload();
    });

  const closeProject = () =>
    run("Reading your skills", async () => {
      await api.closeProject();
      await reload();
    });

  const project = overview?.project;
  return (
    <div className="shell">
      <header>
        <nav aria-label="Pages">
          {PAGES.map((name) => (
            <button
              key={name}
              aria-current={page === name ? "page" : undefined}
              onClick={() => setPage(name)}
            >
              {name}
            </button>
          ))}
        </nav>
        <div className="place">
          <span title={project ?? undefined}>
            {project ? (project.split(/[\\/]/).pop() ?? project) : "All my projects"}
          </span>
          {project && (
            <button disabled={!!busy} onClick={closeProject}>
              Close project
            </button>
          )}
          <button disabled={!!busy} onClick={openProject}>
            Open project
          </button>
        </div>
      </header>

      <p className="status" role="status" data-bad={message?.bad || undefined}>
        {busy ? `${busy}…` : message?.text}
      </p>

      <main>
        {overview && page === "Installed" && (
          <Installed overview={overview} busy={!!busy} request={request} find={() => setPage("Discover")} />
        )}
        {overview && page === "Discover" && (
          <Discover overview={overview} busy={!!busy} run={run} request={request} />
        )}
        {page === "Health" && <HealthPage key={project} run={run} />}
        {overview && page === "History" && (
          <History changes={overview.history} busy={!!busy} undo={() => request({ kind: "undo" })} />
        )}
      </main>

      {plan && <PlanReview plan={plan} agents={overview?.agents ?? []} apply={apply} cancel={cancel} />}
    </div>
  );
}
