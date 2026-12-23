// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Alert02Icon,
  Cancel01Icon,
  CheckmarkCircle02Icon,
  FolderAddIcon,
  Home01Icon,
  Moon02Icon,
  Refresh01Icon,
  Sun03Icon,
} from "@hugeicons/core-free-icons";
import { type MouseEvent, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { api, count, type Run } from "./api";
import type { Offer, PlanView, Request, SkillRow, Update, Wish } from "./bindings";
import { Agents } from "./pages/Agents";
import { DiscoverPlugins } from "./pages/DiscoverPlugins";
import { Context } from "./pages/Context";
import { DiscoverServers } from "./pages/DiscoverServers";
import { DiscoverSkills } from "./pages/DiscoverSkills";
import { checkHealth, HealthPage } from "./pages/Health";
import { History } from "./pages/History";
import { Home } from "./pages/Home";
import { Instructions } from "./pages/Instructions";
import { PluginsPage } from "./pages/Plugins";
import { ProjectPage } from "./pages/Project";
import { ServersPage } from "./pages/Servers";
import { Safety } from "./pages/Safety";
import { Sets } from "./pages/Sets";
import { Settings } from "./pages/Settings";
import { Skills } from "./pages/Skills";
import { Welcome } from "./pages/Welcome";
import { Icon } from "./parts/Icon";
import { Menu, type MenuItem } from "./parts/Menu";
import { OfferDialog } from "./parts/OfferDialog";
import { Palette } from "./parts/Palette";
import { PlanReview } from "./parts/PlanReview";
import { pagesFor, Sidebar } from "./parts/Sidebar";
import { SkillPanel } from "./parts/SkillPanel";
import { Splitter } from "./parts/Splitter";
import { StatusBar } from "./parts/StatusBar";
import { UpdateDialog } from "./parts/UpdateDialog";
import { TitleBar } from "./parts/TitleBar";
import { type Page, tester, useTrail } from "./place";
import { skillMenu } from "./skillMenu";
import { applyTheme } from "./theme";
import { recall, useRemember } from "./remembered";
import { useAdoption } from "./useAdoption";
import { useFirstStart } from "./useFirstStart";
import { LabelsProvider } from "./useLabels";
import { useLink } from "./useLink";
import { useInstalled, useRisky } from "./useInstalled";
import { type Chosen, keyOf } from "./usePluginPlan";
import { useUpdates } from "./useUpdates";

const READ_TIME = 6000;
const SIDEBAR = "sidebar";

/** `start` is where the window opens. */
export function App({ start = "Home" }: { start?: Page }) {
  const { place, go, step, canGoBack, canGoForward } = useTrail({ page: start, filter: "all" });
  const { page } = place;
  const [startServer, setStartServer] = useState<string>();
  const [startPlugin, setStartPlugin] = useState<string>();
  const open = useCallback((next: Page) => {
    setStartServer(undefined);
    setStartPlugin(undefined);
    go({ page: next, filter: "all" });
  }, [go]);
  /** What is looked for, on all three pages that find something. */
  const [words, setWords] = useState("");
  const [sidebar, setSidebar] = useState(() => localStorage.getItem(SIDEBAR) !== "hidden");
  const [menu, setMenu] = useState<{ label: string; x: number; y: number; items: MenuItem[] }>();
  const [last] = useState(recall);
  const [overview, setOverview] = useState(last.overview);
  /** Counts how often everything was read, for pages that read more. */
  const [reads, setReads] = useState(0);
  const [scanned, setScanned] = useState(last.scan);
  const scan = useMemo(() => scanned && new Map(scanned.map((skill) => [skill.name, skill])), [scanned]);
  const [updates, setUpdates] = useState<ReadonlyMap<string, Update>>();
  /** Checked early, so that the page has something to show. */
  const [health, setHealth] = useState(last.health);
  const [relations, setRelations] = useState(last.relations ?? []);
  const [selected, setSelected] = useState<string>();
  const [plan, setPlan] = useState<PlanView>();
  const [undoing, setUndoing] = useState(false);
  /** What an agent asked for, while it is being looked at. */
  const [wished, setWished] = useState<Offer>();
  const updating = useUpdates();
  const firstStart = useFirstStart();
  const [newOpen, setNewOpen] = useState(false);
  const [palette, setPalette] = useState(false);
  const [busy, setBusy] = useState<string>();
  const [canStop, setCanStop] = useState(false);
  const [message, setMessage] = useState<{ text: string; bad: boolean }>();

  const say = useCallback((text: string, bad = false) => setMessage({ text, bad }), []);
  const installed = useInstalled(reads, say, last);
  const { servers, plugins, signs } = installed;
  useRemember({ overview, servers, plugins, signs, scan: scanned, relations, health });
  const risky = useRisky(scan, servers, signs);
  const run: Run = useCallback(async (doing, work, stops = false) => {
    setBusy(doing);
    setCanStop(stops);
    setMessage(undefined);
    try {
      const done = await work();
      if (done) setMessage({ text: done, bad: false });
    } catch (error) {
      if (error === "stopped") setMessage({ text: "Stopped. Nothing was changed.", bad: false });
      else setMessage({ text: String(error), bad: true });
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
      setScanned,
      (error) => setMessage({ text: `Could not check the skills: ${error}`, bad: true }),
    );
    // The page itself says what is wrong with this one.
    checkHealth().then(setHealth, () => setHealth(undefined));
  }, []);

  useEffect(() => {
    if (!last.overview) void run("Reading what your agents have", reload);
    // What was there last time is shown meanwhile, and can be used.
    else reload().catch((error) => say(String(error), true));
  }, [run, reload, say, last]);

  // An agent or the command line may have changed something meanwhile.
  useEffect(() => {
    const look = () => {
      if (busy || document.querySelector("dialog[open]")) return;
      api.overview().then(setOverview, (error) => setMessage({ text: String(error), bad: true }));
    };
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, [busy]);

  const adoption = useAdoption(overview, !!busy, { reload, say });

  const project = !!overview?.project;
  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (document.querySelector("dialog[open]")) return;
      const key = event.key.toLowerCase();
      const pages = pagesFor(project);
      if (event.altKey && (key === "arrowleft" || key === "arrowright")) step(key === "arrowleft" ? -1 : 1);
      else if (key === "f5") void run("Reading what your agents have", reload);
      else if (key === "escape") return setSelected(undefined);
      else if (!event.ctrlKey && !event.metaKey) return;
      else if (key === "k") setPalette(true);
      else if (key === "b") setSidebar((before) => !before);
      else if (key === "r") void run("Reading what your agents have", reload);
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
  // All pages scroll in the same box, and each starts at its top.
  const box = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    if (box.current) box.current.scrollTop = 0;
  }, [place]);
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
    }, true), [run]);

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
      setScanned(undefined);
      setHealth(undefined);
      if (page === "Project") open("Skills");
      setUpdates(undefined);
      setSelected(undefined);
      await reload();
    });

  const review = ({ id, kind, name }: Wish) =>
    move("Opening the suggestion", async () => {
      const offer = await api.review(id);
      if (kind === "skill") return setWished(offer);
      // What it is and needs is on its card, and adding it answers the request.
      setWords(kind === "plugin" ? name.replace(/@[^@]*$/, "") : name);
      open(kind === "plugin" ? "Discover plugins" : "Discover MCP servers");
    });
  const dismiss = (id: string) =>
    void run("Dismissing it", async () => {
      await api.dismiss(id);
      await reload();
    });

  const undoServer = () =>
    void run("Undoing the change", async () => {
      const what = await api.undoServer();
      await reload();
      return `Undone: ${what}.`;
    });

  const checkUpdates = () =>
    void run("Asking the sources what is new", async () => {
      const found = await api.updates();
      setUpdates(new Map(found.map((update) => [update.name, update])));
      const ready = found.filter((update) => update.ready).length;
      return ready > 0 ? `${count(ready, "update")} ready.` : "No updates to install.";
    }, true);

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

  const showServer = useCallback((name: string) => {
    setStartServer(name);
    go({ page: "MCP servers", filter: "all" });
  }, [go]);
  const showPlugin = useCallback((plugin: Chosen) => {
    setStartPlugin(keyOf(plugin));
    go({ page: "Plugins", filter: "all" });
  }, [go]);
  const discover = useCallback((page: Page, wanted: string) => {
    setWords(wanted);
    open(page);
  }, [open]);
  const findServer = useCallback((name: string) => discover("Discover MCP servers", name), [discover]);
  const linked = useLink((link) => {
    if (link.kind === "skill") setWished({ name: link.name, description: "", source: link.source, path: link.name });
    else discover(link.kind === "server" ? "Discover MCP servers" : "Discover plugins", link.kind === "server" ? link.name : link.name.replace(/@[^@]*$/, ""));
  });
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
    { icon: Refresh01Icon, label: "Read everything again", keys: "F5", off: !!busy, act: () => void run("Reading what your agents have", reload) },
    {
      icon: Home01Icon, label: "Show the first start again", off: project,
      act: () => {
        firstStart.again();
        open("Home");
      },
    },
    { icon: Sun03Icon, label: "Light appearance", act: () => applyTheme("light") },
    { icon: Moon02Icon, label: "Dark appearance", act: () => applyTheme("dark") },
  ];

  const skill = overview?.skills.find((one) => one.name === selected);
  const allChecked = scan && servers && (signs || installed.failed.signs);
  const welcoming = firstStart.first && page === "Home" && overview && !project;
  return (
    <LabelsProvider reads={reads} run={run}>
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
          go={open}
          tallies={{ Skills: overview?.skills.length, "MCP servers": servers?.servers.length, Plugins: plugins?.plugins.length }}
          risky={risky.skills + risky.servers + risky.plugins}
          project={overview?.project}
          busy={!!busy}
          openRecent={(path) => move("Opening the project", () => api.openRecent(path))}
          openProject={openProject}
          closeProject={() => move("Reading what your agents have", api.closeProject)}
        />
      )}
      <div className="stage">
        <main ref={box}>
          {!overview && busy && <p className="nothing">Looking at what your agents have. Only the first time takes a moment.</p>}
          {welcoming && (
            <Welcome
              overview={overview}
              servers={servers}
              plugins={plugins}
              risky={allChecked ? risky : undefined}
              health={health}
              reads={reads}
              open={open}
              finish={firstStart.finish}
            />
          )}
          {overview && page === "Home" && !welcoming && (
            <Home
              overview={overview}
              servers={servers}
              plugins={plugins}
              risky={risky}
              test={test}
              updates={updates}
              busy={!!busy}
              ask={ask}
              go={go}
              review={review}
              dismiss={dismiss}
              checkUpdates={checkUpdates}
            />
          )}
          {overview && page === "Skills" && (
            <Skills
              overview={overview}
              filter={place.filter}
              setFilter={(filter) => go({ page: "Skills", filter })}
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
              discover={() => open("Discover skills")}
            />
          )}
          {project && overview && page === "Project" && (
            <ProjectPage
              overview={overview}
              busy={!!busy}
              run={run}
              ask={ask}
              show={visit}
              showServer={showServer}
              showPlugin={showPlugin}
              pluginsChanged={installed.pluginsChanged}
              look={(kind, search) => discover(kind === "skill" ? "Discover skills" : kind === "server" ? "Discover MCP servers" : "Discover plugins", search)}
            />
          )}
          {overview && page === "Safety" && (
            <Safety overview={overview} scan={scan} servers={servers} signs={signs} failed={installed.failed} show={visit} showServer={showServer} showPlugin={showPlugin} mark={mark} />
          )}
          {overview && page === "Discover skills" && (
            <DiscoverSkills key={overview.project} overview={overview} busy={!!busy} run={run} ask={ask} words={words} setWords={setWords} />
          )}
          {overview && page === "Discover MCP servers" && (
            <DiscoverServers key={overview.project} overview={overview} servers={servers} busy={!!busy} run={run} changed={reload} words={words} setWords={setWords} />
          )}
          {overview && page === "Discover plugins" && (
            plugins
              ? <DiscoverPlugins key={overview.project} overview={overview} plugins={plugins} busy={!!busy} run={run} changed={installed.pluginsChanged} words={words} setWords={setWords} />
              : <p className="nothing">Reading the plugins of your agents…</p>
          )}
          {overview && page === "MCP servers" && servers && (
            <ServersPage
              key={`${overview.project} ${startServer}`}
              overview={overview}
              found={servers}
              busy={!!busy}
              run={run}
              relations={relations}
              mark={mark}
              start={startServer}
              showSkill={visit}
              discover={() => open("Discover MCP servers")}
              changed={reload}
            />
          )}
          {overview && page === "Plugins" && (
            plugins
              ? <PluginsPage key={`${overview.project} ${startPlugin}`} overview={overview} found={plugins} allSigns={signs} busy={!!busy} run={run} mark={mark} start={startPlugin} discover={() => open("Discover plugins")} changed={installed.pluginsChanged} />
              : <p className="nothing">Reading the plugins of your agents…</p>
          )}
          {overview && page === "Instructions" && <Instructions key={overview.project} overview={overview} reads={reads} busy={!!busy} run={run} />}
          {overview && page === "Sets" && <Sets key={overview.project} overview={overview} reads={reads} busy={!!busy} run={run} changed={reload} />}
          {overview && page === "Agents" && <Agents overview={overview} servers={servers} plugins={plugins} busy={!!busy} run={run} ask={ask} choose={chooseAgents} changed={reload} showSkills={(id) => go({ page: "Skills", filter: `agent:${id}` })} />}
          {overview && page === "Context" && (
            <Context key={overview.project} overview={overview} reads={reads} show={visit} showServer={showServer} showPlugin={showPlugin} />
          )}
          {page === "Health" && <HealthPage key={overview?.project} found={health} setFound={setHealth} run={run} busy={!!busy} />}
          {overview && page === "History" && (
            <History changes={overview.history} servers={servers?.history ?? []} busy={!!busy} undo={() => ask({ kind: "undo" })} undoServer={undoServer} />
          )}
          {page === "Settings" && <Settings run={run} busy={!!busy} changed={reload} updates={updating} showNew={() => setNewOpen(true)} adoption={adoption} />}
        </main>
        {overview && page === "Skills" && skill && (
          <>
            <Splitter />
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
              written={(name, copied) =>
                copied ? ask({ kind: "update", names: [name] }) : void run("Reading it again", async () => (await reload(), "Saved. Agents read it when they start again."))
              }
              close={() => setSelected(undefined)}
            />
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
      <StatusBar
        overview={overview}
        servers={servers?.servers.length}
        plugins={plugins?.plugins.length}
        risky={allChecked ? risky.skills + risky.servers + risky.plugins : undefined}
        busy={busy}
        stop={canStop ? () => void api.stop() : undefined}
        showSafety={() => open("Safety")}
        newVersion={updating.ready?.version}
        showNew={() => setNewOpen(true)}
      />
      {menu && <Menu {...menu} close={closeMenu} />}
      {plan && <PlanReview plan={plan} agents={overview?.agents ?? []} apply={apply} cancel={cancel} />}
      {linked}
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
        <Palette project={project} skills={overview?.skills ?? []} servers={servers?.servers ?? []} plugins={plugins?.plugins ?? []} commands={commands} go={open} show={visit} showServer={showServer} showPlugin={showPlugin} discover={discover} close={() => setPalette(false)} />
      )}
    </div>
    </LabelsProvider>
  );
}
