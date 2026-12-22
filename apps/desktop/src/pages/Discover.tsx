import {
  Add01Icon,
  ArrowLeft01Icon,
  Delete02Icon,
  Download04Icon,
  Folder01Icon,
  FolderOpenIcon,
  GithubIcon,
  Globe02Icon,
  Search01Icon,
  Tick02Icon,
} from "@hugeicons/core-free-icons";
import { type FormEvent, useCallback, useEffect, useState } from "react";
import { api, type Ask, count, plainSource, type Run } from "../api";
import type { Offer, Overview, Source } from "../bindings";
import { CreateDialog } from "../parts/CreateDialog";
import { Glyph } from "../parts/Glyph";
import { OfferDialog } from "../parts/OfferDialog";
import { AgentIcon, Icon } from "../parts/Icon";

/** Public places that are known to work. Being listed here is no promise that they are safe. */
const EXAMPLES = ["anthropics/skills", "vercel-labs/agent-skills", "web:vercel.com"];

interface Props {
  overview: Overview;
  busy: boolean;
  run: Run;
  ask: Ask;
}

const sourceIcon = (source: string) =>
  source.startsWith("web:") ? Globe02Icon : source.startsWith("path:") ? Folder01Icon : GithubIcon;

export function Discover({ overview, busy, run, ask }: Props) {
  const [address, setAddress] = useState("");
  const [words, setWords] = useState("");
  const [sources, setSources] = useState<Source[]>();
  const [results, setResults] = useState<{ title: string; offers: Offer[] }>();
  const [opened, setOpened] = useState<Offer>();
  const [creating, setCreating] = useState(false);
  const [agents, setAgents] = useState<string[]>(overview.defaultAgents);

  const loadSources = useCallback(async () => setSources(await api.sources()), []);
  useEffect(() => {
    void run("Reading your sources", loadSources);
  }, [run, loadSources]);

  const open = (source: string) =>
    run(`Looking at ${plainSource(source)}`, async () => {
      setResults({ title: plainSource(source), offers: await api.lookAt(source) });
      setAddress("");
      await loadSources();
    });
  const fromFolder = () =>
    void run("Looking in the folder", async () => {
      const offers = await api.lookInFolder();
      if (offers) setResults({ title: "Your folder", offers });
    });
  const create = (name: string, description: string) =>
    void run("Creating the skill", async () => {
      const offers = await api.createSkill(name, description);
      if (!offers) return;
      setResults({ title: "Your new skill", offers });
      return `${name} is ready to be written. Install it when SKILL.md says what you want.`;
    });
  const add = (event: FormEvent) => {
    event.preventDefault();
    if (address.trim()) void open(address.trim());
  };
  const search = (event: FormEvent) => {
    event.preventDefault();
    const wanted = words.trim();
    if (wanted)
      void run("Searching", async () => setResults({ title: `“${wanted}”`, offers: await api.search(wanted) }));
  };
  const forget = (source: string) =>
    run("Removing the source", async () => {
      await api.forgetSource(source);
      await loadSources();
    });

  const install = (offer: Offer) =>
    ask({ kind: "install", source: offer.source, skills: [offer.path || offer.name], agents });
  const installed = new Map(overview.skills.map((skill) => [skill.name, skill.source]));
  const known = new Set(sources?.map(({ source }) => plainSource(source)));
  const examples = EXAMPLES.filter((source) => !known.has(plainSource(source)));
  const choices = overview.agents.filter((agent) => agent.found || agents.includes(agent.id));

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Discover</h1>
          <p className="soft">Search the repositories and websites you have added.</p>
        </div>
        <div className="tools">
          <button disabled={busy} onClick={fromFolder}>
            <Icon of={FolderOpenIcon} />
            From a folder
          </button>
          <button disabled={busy} onClick={() => setCreating(true)}>
            <Icon of={Add01Icon} />
            New skill
          </button>
        </div>
      </div>

      {creating && <CreateDialog create={create} close={() => setCreating(false)} />}
      <form className="search" onSubmit={search}>
        <Icon of={Search01Icon} size={22} />
        <input
          type="search"
          aria-label="Search your sources"
          placeholder={sources?.length === 0 ? "Add a source below, then search it" : "What should your agent be able to do?"}
          value={words}
          disabled={sources?.length === 0}
          onChange={(event) => setWords(event.target.value)}
        />
        <button className="primary" disabled={busy || !words.trim()}>
          Search
        </button>
      </form>

      {results ? (
        <>
          <div className="results-head">
            <button className="ghost" onClick={() => setResults(undefined)}>
              <Icon of={ArrowLeft01Icon} />
              Sources
            </button>
            <h2>{results.title}</h2>
            <span className="soft">{count(results.offers.length, "skill")}</span>
            <fieldset>
              <legend>Install for</legend>
              {choices.map((agent) => (
                <label key={agent.id} className="pick">
                  <input
                    type="checkbox"
                    checked={agents.includes(agent.id)}
                    onChange={(event) =>
                      setAgents(event.target.checked ? [...agents, agent.id] : agents.filter((id) => id !== agent.id))
                    }
                  />
                  <AgentIcon id={agent.id} size={16} />
                  {agent.name}
                </label>
              ))}
              {choices.length === 0 && <span>no agent was found on this computer</span>}
            </fieldset>
          </div>
          {results.offers.length === 0 && <p className="nothing">Nothing found. Try fewer or other words.</p>}
          <ul className="offers">
            {results.offers.map((offer) => {
              const here = installed.get(offer.name) === offer.source;
              return (
                <li key={`${offer.source} ${offer.path}`}>
                  <Glyph name={offer.name} size={44} />
                  <h3>
                    <button aria-label={`Look at ${offer.name}`} onClick={() => setOpened(offer)}>
                      {offer.name}
                    </button>
                  </h3>
                  <small>{plainSource(offer.source)}</small>
                  <p title={offer.description}>{offer.description}</p>
                  <button
                    disabled={busy || here || agents.length === 0}
                    aria-label={here ? `${offer.name} is installed` : `Install ${offer.name}`}
                    onClick={() => install(offer)}
                  >
                    <Icon of={here ? Tick02Icon : Download04Icon} />
                    {here ? "Installed" : "Install"}
                  </button>
                </li>
              );
            })}
          </ul>
          {opened && (
            <OfferDialog
              offer={opened}
              installed={installed.get(opened.name) === opened.source}
              install={agents.length > 0 ? () => install(opened) : undefined}
              close={() => setOpened(undefined)}
            />
          )}
        </>
      ) : (
        <>
          <h2>Your sources</h2>
          <ul className="sources">
            {sources?.map(({ source, skills }) => (
              <li key={source}>
                <button className="source" disabled={busy} onClick={() => open(source)}>
                  <Icon of={sourceIcon(source)} size={24} />
                  <b>{plainSource(source)}</b>
                  <small>{count(skills, "skill")}</small>
                </button>
                <button
                  className="ghost square forget"
                  disabled={busy}
                  aria-label={`Forget ${plainSource(source)}`}
                  title="Forget this source"
                  onClick={() => forget(source)}
                >
                  <Icon of={Delete02Icon} size={16} />
                </button>
              </li>
            ))}
            <li className="add-source">
              <form onSubmit={add}>
                <label htmlFor="address">Add a source</label>
                <div>
                  <input
                    id="address"
                    value={address}
                    spellCheck={false}
                    placeholder="owner/repository"
                    onChange={(event) => setAddress(event.target.value)}
                  />
                  <button className="square" aria-label="Add" disabled={busy || !address.trim()}>
                    <Icon of={Add01Icon} />
                  </button>
                </div>
                <small>For a website: web:example.com</small>
              </form>
            </li>
          </ul>
          {examples.length > 0 && (
            <>
              <h2>To start with</h2>
              <p className="soft">Public sources that work with Prowess. Look at a skill before you trust it.</p>
              <ul className="examples">
                {examples.map((source) => (
                  <li key={source}>
                    <button disabled={busy} onClick={() => open(source)}>
                      <Icon of={sourceIcon(source)} />
                      {plainSource(source)}
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
        </>
      )}
    </div>
  );
}
