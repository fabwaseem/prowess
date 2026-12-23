// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Add01Icon,
  ArrowLeft01Icon,
  FileZipIcon,
  FolderOpenIcon,
  GithubIcon,
} from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useMemo, useState } from "react";
import { api, type Ask, count, plainSource, type Run, takesSkills } from "../api";
import type { Offer, Order, Overview, Source } from "../bindings";
import { CreateDialog } from "../parts/CreateDialog";
import { DiscoverPage, Limits, SortBy } from "../parts/DiscoverPage";
import { DropDown } from "../parts/DropDown";
import { Icon } from "../parts/Icon";
import { InstallFor } from "../parts/InstallFor";
import { OfferGrid } from "../parts/OfferGrid";
import { sourceIcon, Sources } from "../parts/Sources";
import { Topics } from "../parts/Topics";
import { known } from "../parts/Week";
import { usePages } from "../usePages";
import { useWholeList } from "../useWholeList";

/** `owner/repository`, a website or the address of a repository. */
const ADDRESS = /^([\w.-]+\/[\w.-]+|web:\S+|https:\/\/\S+)$/;

const ORDERS: Record<Order, string> = {
  installs: "Most installed",
  trending: "Trending",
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
  /** What is looked for, on every page that finds something. */
  words: string;
  setWords: (words: string) => void;
}

export function DiscoverSkills({ overview, busy, run, ask, words, setWords }: Props) {
  const [sources, setSources] = useState<Source[]>([]);
  const [group, setGroup] = useState<string>();
  const [order, setOrder] = useState<Order>("installs");
  const [limits, setLimits] = useState<ReadonlySet<Limit>>(new Set());
  const [listing, setListing] = useState(false);
  /** What one place has, while it is looked at. */
  const [place, setPlace] = useState<{ title: string; offers: Offer[] }>();
  const [creating, setCreating] = useState(false);
  const [agents, setAgents] = useState<string[]>(() => overview.agents.filter((agent) => takesSkills(agent) && overview.defaultAgents.includes(agent.id)).map(({ id }) => id));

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
  const late = useWholeList(api.wholeList, {
    partial: !!shelf && !shelf.whole,
    keep: order === "installs" && (shelf?.skills.length ?? 0) > FIRST_PART,
    again,
    grow,
  });
  const sizes = useMemo(() => new Map(shelf?.groups), [shelf?.groups]);
  const open = (source: string) =>
    void run(`Looking at ${plainSource(source)}`, async () => {
      setPlace({ title: plainSource(source), offers: await api.lookAt(source) });
      await loadSources();
    }, true);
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
  const fromFile = () =>
    void run("Looking in the file", async () => {
      const offers = await api.lookInFile();
      if (offers) setPlace({ title: "Your file", offers });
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

  const choices = overview.agents.filter((agent) => takesSkills(agent) && (agent.found || agents.includes(agent.id)));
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

  const reset = () => {
    setWords("");
    setGroup(undefined);
    setLimits(new Set());
  };
  return (
    <>
      <DiscoverPage
        title="Discover skills"
        what="skill"
        sizes={shelf}
        coming={shelf && !shelf.whole}
        words={words}
        setWords={setWords}
        placeholder="Search, or owner/repository"
        choice={JSON.stringify([text, group, order, [...limits]])}
        problems={problem ? [problem] : []}
        late={late}
        shown={shelf?.skills.length ?? 0}
        {...{ again, done, more, reset }}
        tools={
          <>
            <button onClick={() => setListing(true)}>
              <Icon of={GithubIcon} size={15} />
              Sources
            </button>
            <DropDown
              label="Install from"
              chosen="This computer"
              icon={<Icon of={FolderOpenIcon} size={15} />}
              items={[
                { icon: FolderOpenIcon, label: "A folder", off: busy, act: fromFolder },
                { icon: FileZipIcon, label: "A .skill or .zip file", off: busy, act: fromFile },
              ]}
            />
            <button disabled={busy} onClick={() => setCreating(true)}>
              <Icon of={Add01Icon} size={15} />
              New skill
            </button>
          </>
        }
        filters={
          <>
            <Topics sizes={sizes} total={shelf?.inAllGroups ?? 0} chosen={group} choose={setGroup} />
            <Limits limits={LIMITS} chosen={limits} choose={setLimits} />
            {pickAgents}
            <SortBy orders={known(ORDERS, shelf?.trending, order)} order={order} setOrder={setOrder} />
          </>
        }
        before={
          ADDRESS.test(text) && (
            <button className="open-source" disabled={busy} onClick={() => open(text)}>
              <Icon of={sourceIcon(text)} size={18} />
              See every skill in {plainSource(text)}
            </button>
          )
        }
        footnote={
          <p>
            That is all. Install counts from skills.sh, {shelf?.made}. Popular does not mean safe: look at a skill before you install it.
          </p>
        }
      >
        {shelf && <OfferGrid {...grid} offers={shelf.skills} rising={order === "trending"} />}
      </DiscoverPage>
      {creating && <CreateDialog create={create} close={() => setCreating(false)} />}
    </>
  );
}
