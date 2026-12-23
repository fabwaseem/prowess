import {
  Add01Icon,
  Alert02Icon,
  ArrowLeft01Icon,
  FolderOpenIcon,
  GithubIcon,
  Search01Icon,
} from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api, type Ask, count, plainSource, type Run } from "../api";
import type { Offer, Order, Overview, Source } from "../bindings";
import { CreateDialog } from "../parts/CreateDialog";
import { Endless } from "../parts/Endless";
import { Icon } from "../parts/Icon";
import { InstallFor } from "../parts/InstallFor";
import { Notice } from "../parts/Notice";
import { OfferGrid } from "../parts/OfferGrid";
import { sourceIcon, Sources } from "../parts/Sources";
import { Topics } from "../parts/Topics";
import { usePages } from "../usePages";

/** `owner/repository`, a website or the address of a repository. */
const ADDRESS = /^([\w.-]+\/[\w.-]+|web:\S+|https:\/\/\S+)$/;

const ORDERS: Record<Order, string> = {
  installs: "Most installed",
  fewest: "Least installed",
  name: "Name, A to Z",
  source: "Publisher",
};

const LIMITS = {
  official: { label: "Official", title: "Published by the maker of the product" },
  calm: { label: "No serious danger signs", title: "By the safety check of the day the skill was read" },
  fresh: { label: "Not installed", title: "Leaves out what you have already" },
};
/** After this many, somebody has scrolled. */
const FIRST_PART = 60;

type Limit = keyof typeof LIMITS;

interface Props {
  overview: Overview;
  busy: boolean;
  run: Run;
  ask: Ask;
}

export function Discover({ overview, busy, run, ask }: Props) {
  const [sources, setSources] = useState<Source[]>([]);
  const [words, setWords] = useState("");
  const [group, setGroup] = useState<string>();
  const [order, setOrder] = useState<Order>("installs");
  const [limits, setLimits] = useState<ReadonlySet<Limit>>(new Set());
  const [listing, setListing] = useState(false);
  /** What one place has, while it is looked at. */
  const [place, setPlace] = useState<{ title: string; offers: Offer[] }>();
  const [creating, setCreating] = useState(false);
  const [agents, setAgents] = useState<string[]>(overview.defaultAgents);

  const loadSources = useCallback(async () => setSources(await api.sources()), []);
  useEffect(() => {
    void run("Reading your sources", loadSources);
  }, [run, loadSources]);

  const text = words.trim();
  const wanted = {
    words: text,
    group: group ?? null,
    order,
    official: limits.has("official"),
    calm: limits.has("calm"),
    without: limits.has("fresh") ? overview.skills.map((skill) => skill.name) : [],
  };
  const { found: shelf, problem, more, done, again, grow } = usePages(wanted, "skills", api.discover);
  // The most installed are there first, and the rest comes while they are looked at.
  const [late, setLate] = useState<string>();
  const [arrived, setArrived] = useState(false);
  const partial = shelf && !shelf.whole;
  useEffect(() => {
    if (!partial) return;
    setLate(undefined);
    api.wholeList().then(() => setArrived(true), (error) => setLate(String(error)));
  }, [partial]);
  useEffect(() => {
    if (!arrived || !partial) return;
    setArrived(false);
    // What is on the screen stays there if the list only got longer.
    if (order === "installs" && shelf.skills.length > FIRST_PART) grow();
    else again();
  }, [arrived, partial, order, shelf, grow, again]);
  const sizes = useMemo(() => new Map(shelf?.groups), [shelf?.groups]);
  // A new choice starts at the top, not where the last list was left.
  const top = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (top.current && top.current.getBoundingClientRect().top < 0) top.current.scrollIntoView();
  }, [text, group, order, limits]);

  const open = (source: string) =>
    void run(`Looking at ${plainSource(source)}`, async () => {
      setPlace({ title: plainSource(source), offers: await api.lookAt(source) });
      await loadSources();
    });
  const forget = (source: string) =>
    void run("Removing the source", async () => {
      await api.forgetSource(source);
      await loadSources();
    });
  const fromFolder = () =>
    void run("Looking in the folder", async () => {
      const offers = await api.lookInFolder();
      if (offers) setPlace({ title: "Your folder", offers });
    });
  const create = (name: string, description: string) =>
    void run("Creating the skill", async () => {
      const offers = await api.createSkill(name, description);
      if (!offers) return;
      setPlace({ title: "Your new skill", offers });
      return `${name} is ready to be written. Install it when SKILL.md says what you want.`;
    });
  const install = (offer: Offer) =>
    ask({ kind: "install", source: offer.source, skills: [offer.path || offer.name], agents });

  const choices = overview.agents.filter((agent) => agent.found || agents.includes(agent.id));
  const grid = { overview, busy, canInstall: agents.length > 0, install };
  const pickAgents = <InstallFor agents={choices} chosen={agents} choose={setAgents} />;
  if (place || listing) {
    return (
      <div className="page">
        <div className="page-head">
          <div className="with-back">
            <button className="ghost" onClick={() => (place ? setPlace(undefined) : setListing(false))}>
              <Icon of={ArrowLeft01Icon} size={16} />
              Back
            </button>
            <div>
              <h1>{place?.title ?? "Your sources"}</h1>
              <p className="soft">
                {place
                  ? count(place.offers.length, "skill")
                  : "The search looks in these too. A source stays here once you have opened it."}
              </p>
            </div>
          </div>
          {place && <div className="tools">{pickAgents}</div>}
        </div>
        {place ? <OfferGrid {...grid} offers={place.offers} /> : <Sources {...{ sources, busy, open, forget }} />}
      </div>
    );
  }

  const toggle = (limit: Limit) => {
    const next = new Set(limits);
    if (!next.delete(limit)) next.add(limit);
    setLimits(next);
  };
  const reset = () => {
    setWords("");
    setGroup(undefined);
    setLimits(new Set());
  };
  return (
    <div className="page discover">
      <div className="page-head">
        <div>
          <h1>Discover</h1>
          <p className="soft">
            {!shelf
              ? "Getting the list of skills…"
              : shelf.fitting === shelf.all
                ? count(shelf.all, "skill")
                : `${shelf.fitting.toLocaleString()} of ${count(shelf.all, "skill")}`}
            {partial && !late && ". The rest of the list is on its way."}
          </p>
        </div>
        <div className="tools">
          <label className="field wide">
            <Icon of={Search01Icon} size={15} />
            <input
              id="filter"
              type="search"
              aria-label="Search skills"
              placeholder="Search, or owner/repository"
              value={words}
              onChange={(event) => setWords(event.target.value)}
            />
          </label>
          <button onClick={() => setListing(true)}>
            <Icon of={GithubIcon} size={15} />
            Sources
          </button>
          <button disabled={busy} onClick={fromFolder}>
            <Icon of={FolderOpenIcon} size={15} />
            From a folder
          </button>
          <button disabled={busy} onClick={() => setCreating(true)}>
            <Icon of={Add01Icon} size={15} />
            New skill
          </button>
        </div>
      </div>
      {creating && <CreateDialog create={create} close={() => setCreating(false)} />}

      <div ref={top} className="narrow-top" />
      <div className="narrow">
        <Topics sizes={sizes} total={shelf?.inAllGroups ?? 0} chosen={group} choose={setGroup} />
        {(Object.keys(LIMITS) as Limit[]).map((limit) => (
          <label key={limit} className="pick" title={LIMITS[limit].title}>
            <input type="checkbox" checked={limits.has(limit)} onChange={() => toggle(limit)} />
            {LIMITS[limit].label}
          </label>
        ))}
        {pickAgents}
        <label className="sort">
          <span>Sort by</span>
          <select value={order} onChange={(event) => setOrder(event.target.value as Order)}>
            {Object.entries(ORDERS).map(([id, label]) => (
              <option key={id} value={id}>
                {label}
              </option>
            ))}
          </select>
        </label>
      </div>

      {problem && (
        <div className="library-note">
          <Notice icon={Alert02Icon} title="Something could not be loaded" lines={[problem]} />
          <button onClick={again}>Try again</button>
        </div>
      )}
      {late && (
        <div className="library-note">
          <Notice icon={Alert02Icon} title="This list is not complete" lines={[`The newest one could not be loaded: ${late}`]} />
        </div>
      )}
      {ADDRESS.test(text) && (
        <button className="open-source" disabled={busy} onClick={() => open(text)}>
          <Icon of={sourceIcon(text)} size={18} />
          See every skill in {plainSource(text)}
        </button>
      )}
      {!shelf && !problem && <p className="nothing">Getting the list of skills. The first time takes a moment.</p>}
      {shelf && <OfferGrid {...grid} offers={shelf.skills} />}
      {shelf && !done && <Endless shown={shelf.skills.length} more={more} />}
      {shelf?.fitting === 0 && (
        <div className="nothing">
          <p>No skill matches.</p>
          <button onClick={reset}>Show all</button>
        </div>
      )}
      {shelf && done && shelf.fitting > 0 && (
        <p className="soft footnote">
          That is all. Install counts from skills.sh, {shelf.made}. Popular does not mean safe: look at a skill before you install it.
        </p>
      )}
    </div>
  );
}
