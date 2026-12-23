// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  CheckmarkBadge01Icon,
  CloudIcon,
  ComputerIcon,
  FilePasteIcon,
  Key01Icon,
  StarIcon,
  Tick02Icon,
} from "@hugeicons/core-free-icons";
import { useMemo, useState } from "react";
import { api, type Run } from "../api";
import type { Overview, ServerCard, ServerOrder, Servers } from "../bindings";
import { DiscoverPage, Limits, SortBy } from "../parts/DiscoverPage";
import { Glyph } from "../parts/Glyph";
import { Icon } from "../parts/Icon";
import { ServerPaste } from "../parts/ServerPaste";
import { Topics } from "../parts/Topics";
import { Week, known } from "../parts/Week";
import { usePages } from "../usePages";
import { useServerPlan } from "../useServerPlan";
import { useWholeList } from "../useWholeList";

const ORDERS: Record<ServerOrder, string> = {
  stars: "Most stars",
  trending: "Trending",
  newest: "Newest",
  name: "Name, A to Z",
  publisher: "Publisher",
};
const LIMITS = {
  verified: { label: "Verified", title: "GitHub has checked who the publisher is" },
  keyless: { label: "No key needed", title: "Works without an account or a key" },
  remote: { label: "Online", title: "Runs at its publisher, so no program starts on this computer" },
};
type Limit = keyof typeof LIMITS;
/** After this many, somebody has scrolled. */
const FIRST_PART = 60;
/** Words that every server could have in its name. */
const NOTHING = /\b(mcp|server)\b/gi;
const few = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });

interface Props {
  overview: Overview;
  servers?: Servers;
  busy: boolean;
  run: Run;
  changed: () => Promise<void>;
  words: string;
  setWords: (words: string) => void;
}

/** Every server of the official MCP registry. */
export function DiscoverServers({ overview, servers, busy, run, changed, words, setWords }: Props) {
  const [group, setGroup] = useState<string>();
  const [order, setOrder] = useState<ServerOrder>("stars");
  const [limits, setLimits] = useState<ReadonlySet<Limit>>(new Set());
  const [pasting, setPasting] = useState(false);
  const { choose, dialogs } = useServerPlan({ overview, servers, run, changed });
  const wanted = {
    words: words.trim(),
    group: group ?? null,
    order,
    verified: limits.has("verified"),
    keyless: limits.has("keyless"),
    remote: limits.has("remote"),
  };
  const { found: shelf, problem, more, done, again, grow } = usePages(wanted, "servers", api.discoverServers);
  const late = useWholeList(api.wholeServerList, {
    partial: !!shelf && !shelf.whole,
    keep: order === "stars" && (shelf?.servers.length ?? 0) > FIRST_PART,
    again,
    grow,
  });
  const sizes = useMemo(() => new Map(shelf?.groups), [shelf?.groups]);
  const have = new Set(servers?.servers.map((server) => server.name));

  const add = (card: ServerCard) =>
    void run("Asking the MCP registry", async () => {
      const offer = await api.lookAtServer(card.name);
      if (offer.ways.length > 0) choose({ offer });
      else return `${card.title} has to be set up by hand. Its page says how.`;
    });
  const openPage = (card: ServerCard) => void run("Opening its page", () => api.openServerPage(card.name));
  const reset = () => {
    setWords("");
    setGroup(undefined);
    setLimits(new Set());
  };
  return (
    <>
      <DiscoverPage
        title="Discover MCP servers"
        what="MCP server"
        sizes={shelf}
        coming={shelf && !shelf.whole}
        words={words}
        setWords={setWords}
        placeholder="What should your agents be able to use?"
        choice={JSON.stringify(wanted)}
        problems={problem ? [problem] : []}
        late={late}
        shown={shelf?.servers.length ?? 0}
        {...{ again, done, more, reset }}
        tools={
          <button onClick={() => setPasting(true)}>
            <Icon of={FilePasteIcon} size={15} />
            From instructions
          </button>
        }
        filters={
          <>
            <Topics sizes={sizes} total={shelf?.inAllGroups ?? 0} chosen={group} choose={setGroup} />
            <Limits limits={LIMITS} chosen={limits} choose={setLimits} />
            <SortBy orders={known(ORDERS, shelf?.trending, order)} order={order} setOrder={setOrder} />
          </>
        }
        footnote={
          <p>
            That is all. From the official MCP registry, {shelf?.made}, with stars from GitHub. Anyone can publish there:
            a name proves who published a server, not that it is good.
          </p>
        }
      >
        {shelf && (
          <ul className="cards" aria-label="MCP servers to add">
            {shelf.servers.map((card) => (
              <Card key={card.name} card={card} rising={order === "trending"} busy={busy} here={have.has(card.shortName)} add={() => add(card)} openPage={() => openPage(card)} />
            ))}
          </ul>
        )}
      </DiscoverPage>
      {pasting && <ServerPaste busy={busy} run={run} choose={choose} close={() => setPasting(false)} />}
      {dialogs}
    </>
  );
}

interface CardProps {
  card: ServerCard;
  /** The list is sorted by how much each has grown. */
  rising: boolean;
  busy: boolean;
  /** There is one with its name already. */
  here: boolean;
  add: () => void;
  openPage: () => void;
}

function Card({ card, rising, busy, here, add, openPage }: CardProps) {
  const { name, title, publisher, description, local, remote, key, stars, verified, repository } = card;
  const byHand = !local && !remote;
  const act = byHand ? openPage : add;
  const off = busy || (byHand && !repository);
  return (
    <li>
      <Glyph name={title.replace(NOTHING, " ").trim() || card.shortName} size={40} />
      <div className="card-name">
        <h3>
          <button aria-label={`Look at ${name}`} title={title} disabled={off} onClick={act}>
            {title}
          </button>
          {verified && (
            <span className="official" role="img" aria-label="Verified" title="GitHub has checked who the publisher is">
              <Icon of={CheckmarkBadge01Icon} size={15} />
            </span>
          )}
        </h3>
        <small title={name}>{publisher}</small>
      </div>
      <p title={description}>{description || "The registry does not describe it."}</p>
      <footer>
        {rising && card.week ? (
          <Week of={card.week} what="stars" />
        ) : !!stars && (
          <span title={`${stars.toLocaleString()} stars on GitHub`}>
            <Icon of={StarIcon} size={13} />
            {few.format(stars)}
          </span>
        )}
        {!byHand && (
          <span title={remote ? "Runs at its publisher" : "Runs as a program on this computer"}>
            <Icon of={remote ? CloudIcon : ComputerIcon} size={14} />
            {remote ? "Online" : "Local"}
          </span>
        )}
        {key && !here && (
          <span title="It needs an account or a key">
            <Icon of={Key01Icon} size={13} />
            Key
          </span>
        )}
        {here && (
          <span className="tag" title="You have a server with this name">
            <Icon of={Tick02Icon} size={12} />
            Name in use
          </span>
        )}
        <button disabled={off} title={byHand ? "Prowess cannot set it up. Its page says how." : undefined} aria-label={byHand ? `Open the page of ${name}` : `Add ${name}`} onClick={act}>
          {byHand ? "By hand" : "Add"}
        </button>
      </footer>
    </li>
  );
}
