import {
  Add01Icon,
  Alert02Icon,
  ArrowLeft01Icon,
  FolderOpenIcon,
  GithubIcon,
  Search01Icon,
} from "@hugeicons/core-free-icons";
import { useCallback, useDeferredValue, useEffect, useMemo, useState } from "react";
import { api, type Ask, count, plainSource, type Run } from "../api";
import type { Offer, Overview, Popular, Source } from "../bindings";
import { CreateDialog } from "../parts/CreateDialog";
import { Icon } from "../parts/Icon";
import { InstallFor } from "../parts/InstallFor";
import { Notice } from "../parts/Notice";
import { type Card, keyOf, OfferGrid, whatIsHere } from "../parts/OfferGrid";
import { sourceIcon, Sources } from "../parts/Sources";
import { GROUPS, type Group, groupOf } from "../topics";

const PAUSE = 250;
const LEAST = 2;
/** `owner/repository`, a website or the address of a repository. */
const ADDRESS = /^([\w.-]+\/[\w.-]+|web:\S+|https:\/\/\S+)$/;

const byName = (a: Card, b: Card) => a.name.localeCompare(b.name);
const byInstalls = (a: Card, b: Card) => (b.installs ?? -1) - (a.installs ?? -1);
const ORDERS = {
  installs: { label: "Most installed", compare: byInstalls },
  fewest: { label: "Least installed", compare: (a: Card, b: Card) => (a.installs ?? Infinity) - (b.installs ?? Infinity) },
  name: { label: "Name, A to Z", compare: byName },
  source: { label: "Publisher", compare: (a: Card, b: Card) => a.source.localeCompare(b.source) || byInstalls(a, b) },
};

const LIMITS = {
  official: { label: "Official", title: "Published by the maker of the product" },
  calm: { label: "No serious danger signs", title: "By the safety check of the day the list was made" },
  fresh: { label: "Not installed", title: "Leaves out what you have already" },
};
type Limit = keyof typeof LIMITS;

interface Props {
  overview: Overview;
  busy: boolean;
  run: Run;
  ask: Ask;
}

export function Discover({ overview, busy, run, ask }: Props) {
  const [popular, setPopular] = useState<Popular>();
  const [problem, setProblem] = useState<string>();
  const [sources, setSources] = useState<Source[]>([]);
  /** What the sources that the user added have for the words. */
  const [own, setOwn] = useState<Offer[]>([]);
  const [words, setWords] = useState("");
  const [group, setGroup] = useState<Group>();
  const [order, setOrder] = useState<keyof typeof ORDERS>("installs");
  const [limits, setLimits] = useState<ReadonlySet<Limit>>(new Set());
  const [listing, setListing] = useState(false);
  /** What one place has, while it is looked at. */
  const [place, setPlace] = useState<{ title: string; offers: Offer[] }>();
  const [creating, setCreating] = useState(false);
  const [agents, setAgents] = useState<string[]>(overview.defaultAgents);

  const loadPopular = useCallback(() => {
    setProblem(undefined);
    api.popular().then(setPopular, (error) => setProblem(String(error)));
  }, []);
  const loadSources = useCallback(async () => setSources(await api.sources()), []);
  useEffect(loadPopular, [loadPopular]);
  useEffect(() => {
    void run("Reading your sources", loadSources);
  }, [run, loadSources]);

  const text = words.trim();
  useEffect(() => {
    if (text.length < LEAST) return setOwn([]);
    let current = true;
    const timer = setTimeout(
      () =>
        api.search(text).then(
          (found) => current && setOwn(found),
          (error) => current && setProblem(String(error)),
        ),
      PAUSE,
    );
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [text]);

  const wanted = useDeferredValue(text.toLowerCase());
  const here = useMemo(() => whatIsHere(overview), [overview]);
  const all = useMemo(
    () => (popular?.skills ?? []).map((skill): Card & { group: Group } => ({ ...skill, group: groupOf(skill) })),
    [popular],
  );
  /** Everything but the group, so that each group can say how many it has. */
  const matching = useMemo(() => {
    const parts = wanted.split(/\s+/).filter(Boolean);
    const known = new Set(all.map(keyOf));
    const more: typeof all = own.filter((offer) => !known.has(keyOf(offer))).map((offer) => ({ ...offer, group: groupOf(offer) }));
    const fits = ({ name, source, description }: Offer) => {
      const inside = `${name} ${source} ${description}`.toLowerCase();
      return parts.every((part) => inside.includes(part));
    };
    return [...all.filter(fits), ...more].filter(
      (card) =>
        (!limits.has("official") || card.official) &&
        (!limits.has("calm") || (card.danger !== "critical" && card.danger !== "high")) &&
        (!limits.has("fresh") || !here(card)),
    );
  }, [all, own, wanted, limits, here]);
  const shown = useMemo(() => {
    const { compare } = ORDERS[order];
    // Someone who types a name wants that skill first.
    const exact = (card: Card) => (wanted && card.name.toLowerCase() === wanted ? 0 : 1);
    const picked = matching.filter((card) => !group || card.group === group);
    return picked.sort((a, b) => exact(a) - exact(b) || compare(a, b));
  }, [matching, group, order, wanted]);
  const sizes = useMemo(() => Map.groupBy(matching, (card) => card.group), [matching]);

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
            {shown.length === all.length || !popular ? count(shown.length, "skill") : `${shown.length} of ${count(all.length, "skill")}`}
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

      <div className="groups" role="group" aria-label="Topic">
        <button aria-pressed={!group} onClick={() => setGroup(undefined)}>
          All <small>{matching.length}</small>
        </button>
        {GROUPS.map((name) => {
          const size = sizes.get(name)?.length ?? 0;
          return (
            <button key={name} aria-pressed={group === name} disabled={size === 0 && group !== name} onClick={() => setGroup(group === name ? undefined : name)}>
              {name} <small>{size}</small>
            </button>
          );
        })}
      </div>
      <div className="narrow">
        {(Object.keys(LIMITS) as Limit[]).map((limit) => (
          <label key={limit} className="pick" title={LIMITS[limit].title}>
            <input type="checkbox" checked={limits.has(limit)} onChange={() => toggle(limit)} />
            {LIMITS[limit].label}
          </label>
        ))}
        {pickAgents}
        <label className="sort">
          <span>Sort by</span>
          <select value={order} onChange={(event) => setOrder(event.target.value as keyof typeof ORDERS)}>
            {Object.entries(ORDERS).map(([id, { label }]) => (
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
          <button onClick={loadPopular}>Try again</button>
        </div>
      )}
      {ADDRESS.test(text) && (
        <button className="open-source" disabled={busy} onClick={() => open(text)}>
          <Icon of={sourceIcon(text)} size={18} />
          See every skill in {plainSource(text)}
        </button>
      )}
      {!popular && !problem && <p className="nothing">Getting the popular skills…</p>}
      <OfferGrid {...grid} offers={shown} />
      {popular && shown.length === 0 && (
        <div className="nothing">
          <p>No skill matches.</p>
          <button onClick={reset}>Show all</button>
        </div>
      )}
      {popular && shown.length > 0 && (
        <p className="soft footnote">
          Install counts from skills.sh, {popular.made}. Popular does not mean safe: look at a skill before you install it.
        </p>
      )}
    </div>
  );
}
