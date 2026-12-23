import { Alert02Icon, ArrowLeft01Icon, Search01Icon, StarIcon, Tick02Icon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { api, count } from "../api";
import type { PluginCard } from "../bindings";
import { type Ask, keyOf } from "../pages/Plugins";
import { usePages } from "../usePages";
import { AgentPick } from "./AgentPick";
import { Endless } from "./Endless";
import { Glyph } from "./Glyph";
import { AgentIcon, Icon } from "./Icon";
import { Notice } from "./Notice";

const few = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });

interface Props {
  /** Those here, and whether their program is there to install something. */
  agents: [id: string, hasProgram: boolean][];
  nameOf: (agent: string) => string;
  /** Keys of the plugins that are installed. */
  have: ReadonlySet<string>;
  busy: boolean;
  ask: Ask;
  back: () => void;
}

/** Every plugin that the agents here could have. */
export function PluginFinder({ agents, nameOf, have, busy, ask, back }: Props) {
  const [words, setWords] = useState("");
  const [agent, setAgent] = useState<string>();
  const wanted = { words: words.trim(), agents: agents.map(([id]) => id), agent: agent ?? null };
  const { found, problem, more, done, again } = usePages(wanted, "cards", api.discoverPlugins);
  const able = new Map(agents);
  const problems = [...(problem ? [problem] : []), ...(found?.missing ?? [])];
  return (
    <div className="page discover">
      <div className="page-head">
        <div className="with-back">
          <button className="ghost" onClick={back}>
            <Icon of={ArrowLeft01Icon} size={16} />
            Back
          </button>
          <div>
            <h1>Find plugins</h1>
            <p className="soft">{found ? count(found.fitting, "plugin") : "Getting the lists…"}</p>
          </div>
        </div>
        <div className="tools">
          <label className="field wide">
            <Icon of={Search01Icon} size={15} />
            <input
              id="filter"
              type="search"
              autoFocus
              aria-label="Search plugins"
              placeholder="What should your agent be able to do?"
              value={words}
              onChange={(event) => setWords(event.target.value)}
            />
          </label>
        </div>
      </div>
      <div className="narrow">
        <AgentPick
          agents={(found?.agents ?? []).map(({ agent: id, fitting }) => ({ id, name: nameOf(id), size: fitting }))}
          chosen={agent}
          choose={setAgent}
        />
      </div>
      {problems.length > 0 && (
        <div className="library-note">
          <Notice icon={Alert02Icon} title="Something could not be loaded" lines={problems} />
          <button onClick={again}>Try again</button>
        </div>
      )}
      {!found && !problem && <p className="nothing">Getting the lists of plugins. The first time takes a moment.</p>}
      {found && (
        <ul className="cards" aria-label="Plugins to install">
          {found.cards.map((card) => (
            <Card
              key={card.number}
              card={card}
              agent={nameOf(card.agent)}
              installed={have.has(keyOf(card))}
              able={!!able.get(card.agent)}
              busy={busy}
              look={() => ask({ kind: "install", number: card.number, id: card.id, reach: "user" })}
            />
          ))}
        </ul>
      )}
      {found && !done && <Endless shown={found.cards.length} more={more} />}
      {found?.fitting === 0 && problems.length === 0 && <p className="nothing">No plugin matches.</p>}
      {found && done && found.fitting > 0 && (
        <ul className="soft footnote">
          {found.agents
            .filter((source) => !agent || source.agent === agent)
            .map((source) => (
              <li key={source.agent}>
                {nameOf(source.agent)}: {source.about}
              </li>
            ))}
        </ul>
      )}
    </div>
  );
}

interface CardProps {
  card: PluginCard;
  agent: string;
  installed: boolean;
  able: boolean;
  busy: boolean;
  look: () => void;
}

function Card({ card, agent, installed, able, busy, look }: CardProps) {
  const { name, source, description, stars, closed } = card;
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
        {stars != null && (
          <span title={`${stars.toLocaleString()} stars on GitHub`}>
            <Icon of={StarIcon} size={13} />
            {few.format(stars)}
          </span>
        )}
        <button className={installed ? "ghost" : undefined} disabled={busy || installed || !!why} title={why} aria-label={installed ? `${name} is installed` : `Install ${name}`} onClick={look}>
          {installed && <Icon of={Tick02Icon} size={15} />}
          {installed ? "Installed" : closed ? "By hand" : "Install"}
        </button>
      </footer>
    </li>
  );
}
