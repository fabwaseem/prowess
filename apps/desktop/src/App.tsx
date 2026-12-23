import {
  Alert02Icon,
  Cancel01Icon,
  CheckmarkCircle02Icon,
  FolderAddIcon,
  Moon02Icon,
  Refresh01Icon,
  Sun03Icon,
} from "@hugeicons/core-free-icons";
import { type MouseEvent, useCallback, useEffect, useMemo, useState } from "react";
import { api, count, type Run } from "./api";
import type { Offer, Overview, PlanView, Relation, Request, Scanned, SkillRow, Update } from "./bindings";
import { Agents } from "./pages/Agents";
import { Discover } from "./pages/Discover";
import { checkHealth, type Checked, HealthPage } from "./pages/Health";
import { History } from "./pages/History";
import { type Chosen, keyOf, PluginsPage } from "./pages/Plugins";
import { ProjectPage } from "./pages/Project";
import { Servers, type Start } from "./pages/Servers";
import { Safety } from "./pages/Safety";
import { Settings } from "./pages/Settings";
import { Skills } from "./pages/Skills";
import { Icon } from "./parts/Icon";
import { Menu, type MenuItem } from "./parts/Menu";
import { OfferDialog } from "./parts/OfferDialog";
import { Palette } from "./parts/Palette";
import { PlanReview } from "./parts/PlanReview";
import { pagesFor, Sidebar } from "./parts/Sidebar";
import { SkillPanel } from "./parts/SkillPanel";
import { Splitter } from "./parts/Splitter";
import { StatusBar } from "./parts/StatusBar";
import { Summary } from "./parts/Summary";
import { UpdateDialog } from "./parts/UpdateDialog";
import { TitleBar } from "./parts/TitleBar";
import { type Page, tester, useTrail } from "./place";
import { skillMenu } from "./skillMenu";
import { applyTheme } from "./theme";
import { useAdoption } from "./useAdoption";
import { useUpdates } from "./useUpdates";

const READ_TIME = 6000;
const SIDEBAR = "sidebar";

export function App() {
  const { place, go, step, canGoBack, canGoForward } = useTrail({ page: "Skills", filter: "all" });
  const { page } = place;
  const [startServer, setStartServer] = useState<Start>();
  const [startPlugin, setStartPlugin] = useState<string>();
  const open = useCallback((next: Page) => {
    setStartServer(undefined);
    setStartPlugin(undefined);
    go({ page: next, filter: "all" });
  }, [go]);
  const [sidebar, setSidebar] = useState(() => localStorage.getItem(SIDEBAR) !== "hidden");
  const [menu, setMenu] = useState<{ label: string; x: number; y: number; items: MenuItem[] }>();
  const [overview, setOverview] = useState<Overview>();
  /** Counts how often everything was read, for pages that read more. */
  const [reads, setReads] = useState(0);
  const [scan, setScan] = useState<ReadonlyMap<string, Scanned>>();
  const [updates, setUpdates] = useState<ReadonlyMap<string, Update>>();
  /** Checked early, so that the page has something to show. */
  const [health, setHealth] = useState<Checked>();
  const [relations, setRelations] = useState<Relation[]>([]);
  const [selected, setSelected] = useState<string>();
  const [plan, setPlan] = useState<PlanView>();
  const [undoing, setUndoing] = useState(false);
  /** What an agent asked for, while it is being looked at. */
  const [wished, setWished] = useState<Offer>();
  const updating = useUpdates();
  const [newOpen, setNewOpen] = useState(false);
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

  const reload = useCallback(async () => {
    setOverview(await api.overview());
    setReads((before) => before + 1);
    api.relations().then(setRelations, (error) => setMessage({ text: `Could not see what belongs together: ${error}`, bad: true }));
    // Takes longer, and nothing has to wait for it.
    api.scan().then(
      (found) => setScan(new Map(found.map((skill) => [skill.name, skill]))),
      (error) => setMessage({ text: `Could not check the skills: ${error}`, bad: true }),
    );
    // The page itself says what is wrong with this one.
    checkHealth().then(setHealth, () => setHealth(undefined));
  }, []);

  useEffect(() => {
    void run("Reading your skills", reload);
  }, [run, reload]);

  // An agent or the command line may have changed something meanwhile.
  useEffect(() => {
    const look = () => {
      if (busy || document.querySelector("dialog[open]")) return;
      api.overview().then(setOverview, (error) => setMessage({ text: String(error), bad: true }));
    };
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, [busy]);

  const say = useCallback((text: string, bad = false) => setMessage({ text, bad }), []);
  const adoption = useAdoption(overview, !!busy, { reload, say });

  const project = !!overview?.project;
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (document.querySelector("dialog[open]")) return;
      const key = event.key.toLowerCase();
      const pages = pagesFor(project);
      if (event.altKey && (key === "arrowleft" || key === "arrowright")) step(key === "arrowleft" ? -1 : 1);
      else if (key === "f5") void run("Reading your skills", reload);
      else if (key === "escape") return setSelected(undefined);
      else if (!event.ctrlKey && !event.metaKey) return;
      else if (key === "k") setPalette(true);
      else if (key === "b") setSidebar((before) => !before);
      else if (key === "r") void run("Reading your skills", reload);
      else if (key === ",") open("Settings");
      else if (key === "f") document.getElementById("filter")?.focus();
      else if (pages[Number(key) - 1]) open(pages[Number(key) - 1]!);
      else return;
      event.preventDefault();
    };
    // The menu of a web page has nothing to offer here, except where one types.
    const plain = (event: Event) => {
      if (!(event.target instanceof Element && event.target.closest("input"))) event.preventDefault();
    };
    window.addEventListener("keydown", press);
    window.addEventListener("contextmenu", plain);
    return () => {
      window.removeEventListener("keydown", press);
      window.removeEventListener("contextmenu", plain);
    };
  }, [open, project, reload, run, step]);
  useEffect(() => localStorage.setItem(SIDEBAR, sidebar ? "shown" : "hidden"), [sidebar]);

  // Good news goes by itself; a problem stays until it is read.
  useEffect(() => {
    if (!message || message.bad) return;
    const timer = setTimeout(() => setMessage(undefined), READ_TIME);
    return () => clearTimeout(timer);
  }, [message]);

  const ask = useCallback((wanted: Request) =>
    void run("Working out what would change", async () => {
      const found = await api.plan(wanted);
      if (found.items.length + found.servers.length + found.skipped.length === 0) {
        return wanted.kind === "adopt"
          ? "No tool noted where these skills came from, so Prowess cannot take them over. They keep working as they are."
          : "Nothing to change.";
      }
      setUndoing(wanted.kind === "undo");
      setPlan(found);
    }), [run]);

  const apply = (allowCritical: boolean, also: string[]) =>
    void run("Making the changes", async () => {
      if (!plan) return;
      setPlan(undefined);
      // Who undoes it does not want it to happen again.
      if (undoing && overview?.history[0]?.command === "adopt") adoption.setAuto(false);
      try {
        await api.apply(plan.id, allowCritical, also);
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
      setScan(undefined);
      setHealth(undefined);
      if (page === "Project") open("Skills");
      setUpdates(undefined);
      setSelected(undefined);
      await reload();
    });

  const review = (id: string) => move("Opening the suggestion", async () => setWished(await api.review(id)));
  const dismiss = (id: string) =>
    void run("Dismissing it", async () => {
      await api.dismiss(id);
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

  const mark = useCallback(
    (ids: string[], safe: boolean) =>
      void run("Saving", async () => {
        await api.markSafe(ids, safe);
        await reload();
      }),
    [run, reload],
  );

  const show = useCallback((name: string) => {
    setSelected(name);
  }, []);
  /** From another page: the skill may not be in the group that was listed last. */
  const visit = useCallback((name: string) => {
    open("Skills");
    setSelected(name);
  }, [open]);

  const toServer = useCallback((name: string, find: boolean) => {
    setStartServer({ name, find });
    go({ page: "MCP servers", filter: "all" });
  }, [go]);
  const showServer = useCallback((name: string) => toServer(name, false), [toServer]);
  const showPlugin = useCallback((plugin: Chosen) => {
    setStartPlugin(keyOf(plugin));
    go({ page: "Plugins", filter: "all" });
  }, [go]);
  const findServer = useCallback((name: string) => toServer(name, true), [toServer]);
  const withServer = useMemo(() => new Set(relations.map((relation) => relation.skill)), [relations]);

  const test = useMemo(() => tester(scan, updates), [scan, updates]);
  const agents = overview?.agents;
  const openMenu = useCallback(
    (event: MouseEvent, skill: SkillRow) => {
      event.preventDefault();
      event.stopPropagation();
      // A key press or a button has no place of its own.
      const { left, bottom } = event.currentTarget.getBoundingClientRect();
      const [x, y] = event.type === "contextmenu" && event.clientX > 0 ? [event.clientX, event.clientY] : [left, bottom + 4];
      const items = skillMenu(skill, { agents: agents ?? [], busy: !!busy, inProject: project, ask, run, show });
      setMenu({ label: skill.name, x, y, items });
    },
    [agents, busy, project, ask, run, show],
  );
  const closeMenu = useCallback(() => setMenu(undefined), []);

  const openProject = () => move("Opening the project", api.chooseProject);
  const commands: MenuItem[] = [
    { icon: Refresh01Icon, label: "Check for updates", off: !!busy, act: checkUpdates },
    { icon: FolderAddIcon, label: "Open a project folder", off: !!busy, act: openProject },
    { icon: Refresh01Icon, label: "Read everything again", keys: "F5", off: !!busy, act: () => void run("Reading your skills", reload) },
    { icon: Sun03Icon, label: "Light appearance", act: () => applyTheme("light") },
    { icon: Moon02Icon, label: "Dark appearance", act: () => applyTheme("dark") },
  ];

  const skill = overview?.skills.find((one) => one.name === selected);
  return (
    <div className="shell" data-sidebar={sidebar || undefined}>
      <TitleBar
        sidebar={sidebar}
        toggleSidebar={() => setSidebar(!sidebar)}
        back={canGoBack ? () => step(-1) : undefined}
        forward={canGoForward ? () => step(1) : undefined}
        search={() => setPalette(true)}
      />
      {sidebar && (
        <Sidebar
          place={place}
          go={go}
          overview={overview}
          test={test}
          busy={!!busy}
          openRecent={(path) => move("Opening the project", () => api.openRecent(path))}
          openProject={openProject}
          closeProject={() => move("Reading your skills", api.closeProject)}
        />
      )}
      <div className="stage">
        <main>
          {overview && page === "Skills" && (
            <Skills
              overview={overview}
              filter={place.filter}
              test={test}
              scan={scan}
              updates={updates}
              withServer={withServer}
              selected={skill?.name}
              busy={!!busy}
              ask={ask}
              show={show}
              menu={openMenu}
              checkUpdates={checkUpdates}
              discover={() => open("Discover")}
            />
          )}
          {project && overview && page === "Project" && (
            <ProjectPage overview={overview} busy={!!busy} run={run} ask={ask} show={visit} showServer={showServer} />
          )}
          {overview && page === "Safety" && <Safety scan={scan} reads={reads} show={visit} showServer={showServer} showPlugin={showPlugin} mark={mark} />}
          {overview && page === "Discover" && (
            <Discover key={overview.project} overview={overview} busy={!!busy} run={run} ask={ask} />
          )}
          {overview && page === "MCP servers" && (
            <Servers key={overview.project} overview={overview} reads={reads} busy={!!busy} run={run}
              relations={relations}
              mark={mark}
              start={startServer}
              showSkill={visit}
              changed={reload}
            />
          )}
          {overview && page === "Plugins" && (
            <PluginsPage key={overview.project} overview={overview} reads={reads} busy={!!busy} run={run} mark={mark} start={startPlugin} />
          )}
          {overview && page === "Agents" && <Agents overview={overview} busy={!!busy} run={run} choose={chooseAgents} />}
          {page === "Health" && <HealthPage key={overview?.project} found={health} setFound={setHealth} run={run} busy={!!busy} />}
          {overview && page === "History" && (
            <History changes={overview.history} busy={!!busy} undo={() => ask({ kind: "undo" })} />
          )}
          {page === "Settings" && <Settings run={run} busy={!!busy} updates={updating} showNew={() => setNewOpen(true)} adoption={adoption} />}
        </main>
        {overview && page === "Skills" && (
          <>
            <Splitter />
            {skill ? (
              <SkillPanel
                key={skill.name}
                skill={skill}
                agents={overview.agents}
                update={updates?.get(skill.name)}
                busy={!!busy}
                ask={ask}
                menu={openMenu}
                relations={relations.filter((one) => one.skill === skill.name)}
                why={adoption.left.get(skill.name)}
                looking={adoption.looking}
                showServer={showServer}
                findServer={findServer}
                mark={mark}
                close={() => setSelected(undefined)}
              />
            ) : (
              <Summary overview={overview} test={test} updates={updates} busy={!!busy} ask={ask} go={go} review={review} dismiss={dismiss} checkUpdates={checkUpdates} />
            )}
          </>
        )}
        <div className="toasts" role="status">
          {message && !busy && (
            <div className="toast" data-bad={message.bad || undefined}>
              <Icon of={message.bad ? Alert02Icon : CheckmarkCircle02Icon} />
              <span>{message.text}</span>
              <button className="ghost square" aria-label="Dismiss" onClick={() => setMessage(undefined)}>
                <Icon of={Cancel01Icon} size={15} />
              </button>
            </div>
          )}
        </div>
      </div>
      <StatusBar overview={overview} scanned={!!scan} test={test} busy={busy} go={go} newVersion={updating.ready?.version} showNew={() => setNewOpen(true)} />
      {menu && <Menu {...menu} close={closeMenu} />}
      {plan && <PlanReview plan={plan} agents={overview?.agents ?? []} apply={apply} cancel={cancel} />}
      {wished && overview && (
        <OfferDialog
          offer={wished}
          installed={overview.skills.some((one) => one.name === wished.name && one.source === wished.source)}
          install={
            overview.defaultAgents.length > 0
              ? () => ask({ kind: "install", source: wished.source, skills: [wished.path], agents: overview.defaultAgents })
              : undefined
          }
          close={() => setWished(undefined)}
        />
      )}
      {newOpen && updating.ready && (
        <UpdateDialog
          found={updating.ready}
          install={() => void run("Installing the new version", api.installUpdate)}
          close={() => setNewOpen(false)}
        />
      )}
      {palette && (
        <Palette project={project} skills={overview?.skills ?? []} commands={commands} go={open} show={visit} close={() => setPalette(false)} />
      )}
    </div>
  );
}
