// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Download04Icon, StarIcon, Tick02Icon } from "@hugeicons/core-free-icons";
import { useMemo, useState } from "react";
import { api, type Run } from "../api";
import type { Overview, PluginCard, PluginOrder, Plugins } from "../bindings";
import { AgentPick } from "../parts/AgentPick";
import { DiscoverPage, Limits, SortBy } from "../parts/DiscoverPage";
import { Glyph } from "../parts/Glyph";
import { AgentIcon, Icon } from "../parts/Icon";
import { Topics } from "../parts/Topics";
import { Week, known } from "../parts/Week";
import { usePages } from "../usePages";
import { keyOf, usePluginPlan } from "../usePluginPlan";

const ORDERS: Record<PluginOrder, string> = {
  popular: "Most popular",
  trending: "Trending",
  name: "Name, A to Z",
  publisher: "Publisher",
};
const LIMITS = { fresh: { label: "Not installed", title: "Leaves out what you have already" } };
type Limit = keyof typeof LIMITS;
const few = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });

interface Props {
  overview: Overview;
  plugins: Plugins;
  busy: boolean;
  run: Run;
  changed: () => Promise<void>;
  words: string;
  setWords: (words: string) => void;
}

/** Every plugin that the agents here could have. */
export function DiscoverPlugins({ overview, plugins, busy, run, changed, words, setWords }: Props) {
  const [agent, setAgent] = useState<string>();
  const [group, setGroup] = useState<string>();
  const [order, setOrder] = useState<PluginOrder>("popular");
  const [limits, setLimits] = useState<ReadonlySet<Limit>>(new Set());
  const { ask, nameOf, dialogs } = usePluginPlan({ overview, busy, run, changed });
  const wanted = {
    words: words.trim(),
    agents: plugins.agents.map(([id]) => id),
    agent: agent ?? null,
    group: group ?? null,
    order,
    without: limits.has("fresh") ? plugins.plugins.map((one): [string, string] => [one.agent, one.id]) : [],
  };
  const { found, problem, more, done, again } = usePages(wanted, "cards", api.discoverPlugins);
  const sizes = useMemo(() => new Map(found?.groups), [found?.groups]);
  const able = new Map(plugins.agents);
  const have = new Set(plugins.plugins.map(keyOf));
  const reset = () => {
    setWords("");
    setGroup(undefined);
    setAgent(undefined);
    setLimits(new Set());
  };
  return (
    <>
      <DiscoverPage
        title="Discover plugins"
        what="plugin"
        sizes={found}
        words={words}
        setWords={setWords}
        placeholder="What should your agent be able to do?"
        choice={JSON.stringify([words.trim(), agent, group, order, [...limits]])}
        problems={[...(problem ? [problem] : []), ...(found?.missing ?? [])]}
        shown={found?.cards.length ?? 0}
        {...{ again, done, more, reset }}
        filters={
          <>
            <Topics sizes={sizes} total={found?.inAllGroups ?? 0} chosen={group} choose={setGroup} />
            <AgentPick
              agents={(found?.agents ?? []).map(({ agent: id, fitting }) => ({ id, name: nameOf(id), size: fitting }))}
              chosen={agent}
              choose={setAgent}
            />
            <Limits limits={LIMITS} chosen={limits} choose={setLimits} />
            <SortBy orders={known(ORDERS, found?.trending, order)} order={order} setOrder={setOrder} />
          </>
        }
        footnote={
          <ul>
            {found?.agents
              .filter((source) => !agent || source.agent === agent)
              .map((source) => (
                <li key={source.agent}>
                  {nameOf(source.agent)}: {source.about}
                </li>
              ))}
          </ul>
        }
      >
        {found && (
          <ul className="cards" aria-label="Plugins to install">
            {found.cards.map((card) => (
              <Card
                key={card.number}
                card={card}
                rising={order === "trending"}
                agent={nameOf(card.agent)}
                installed={have.has(keyOf(card))}
                able={!!able.get(card.agent)}
                busy={busy}
                look={() => ask({ kind: "install", number: card.number, id: card.id, reach: "user" })}
              />
            ))}
          </ul>
        )}
      </DiscoverPage>
      {dialogs}
    </>
  );
}

interface CardProps {
  card: PluginCard;
  /** The list is sorted by how much each has grown. */
  rising: boolean;
  agent: string;
  installed: boolean;
  able: boolean;
  busy: boolean;
  look: () => void;
}

function Card({ card, rising, agent, installed, able, busy, look }: CardProps) {
  const { name, source, description, stars, installs, closed } = card;
  const why = closed ? `${closed}. Install it with ${agent} itself.` : able ? undefined : `The ${agent} command is not on this computer, and only it can install plugins`;
  return (
    <li>
      <Glyph name={name} size={40} />
      <div className="card-name">
        <h3>
          <button aria-label={`Look at ${name}`} title={name} disabled={busy || installed || !!why} onClick={look}>
            {name}
          </button>
        </h3>
        <small title={source}>{card.author ?? source}</small>
      </div>
      <p title={description}>{description || (why ? "The list does not describe it." : "The list does not describe it. Look at it to see what it brings.")}</p>
      <footer>
        <span title={`For ${agent}`}>
          <AgentIcon id={card.agent} size={14} />
          {agent}
        </span>
        {rising && card.week ? (
          <Week of={card.week} what="installs" />
        ) : installs != null ? (
          <span title={`${installs.toLocaleString()} installs, counted by the maker of ${agent}`}>
            <Icon of={Download04Icon} size={14} />
            {few.format(installs)}
          </span>
        ) : (
          !!stars && (
            <span title={`${stars.toLocaleString()} stars on GitHub`}>
              <Icon of={StarIcon} size={13} />
              {few.format(stars)}
            </span>
          )
        )}
        <button className={installed ? "ghost" : undefined} disabled={busy || installed || !!why} title={why} aria-label={installed ? `${name} is installed` : `Install ${name}`} onClick={look}>
          {installed && <Icon of={Tick02Icon} size={15} />}
          {installed ? "Installed" : closed ? "By hand" : "Install"}
        </button>
      </footer>
    </li>
  );
}
