import { type FormEvent, useCallback, useEffect, useState } from "react";
import { api, count, plainSource } from "./api";
import type { Offer, Overview, Request, Source } from "./bindings";

interface Props {
  overview: Overview;
  busy: boolean;
  run: (doing: string, work: () => Promise<string | void>) => Promise<void>;
  request: (wanted: Request) => void;
}

export function Discover({ overview, busy, run, request }: Props) {
  const found = overview.agents.filter((agent) => agent.found).map((agent) => agent.id);
  const [address, setAddress] = useState("");
  const [words, setWords] = useState("");
  const [sources, setSources] = useState<Source[]>([]);
  const [offers, setOffers] = useState<Offer[]>();
  const [agents, setAgents] = useState<string[]>(found);

  const loadSources = useCallback(async () => setSources(await api.sources()), []);
  useEffect(() => {
    void run("Reading your sources", loadSources);
  }, [run, loadSources]);

  const open = (source: string) =>
    run(`Looking at ${plainSource(source)}`, async () => {
      setOffers(await api.lookAt(source));
      setWords("");
      await loadSources();
    });

  const submitAddress = (event: FormEvent) => {
    event.preventDefault();
    if (address.trim()) void open(address.trim());
  };
  const submitSearch = (event: FormEvent) => {
    event.preventDefault();
    if (words.trim()) void run("Searching", async () => setOffers(await api.search(words)));
  };
  const forget = (source: string) =>
    run("Removing the source", async () => {
      await api.forgetSource(source);
      setOffers((before) => before?.filter((offer) => offer.source !== source));
      await loadSources();
    });

  const installed = new Map(overview.skills.map((skill) => [skill.name, skill.source]));
  return (
    <div className="discover">
      <aside>
        <form onSubmit={submitAddress}>
          <label htmlFor="address">Add a source</label>
          <div className="pair">
            <input
              id="address"
              value={address}
              spellCheck={false}
              placeholder="owner/repository or web:example.com"
              onChange={(event) => setAddress(event.target.value)}
            />
            <button disabled={busy || !address.trim()}>Add</button>
          </div>
        </form>
        <ul aria-label="Your sources">
          {sources.map(({ source, skills }) => (
            <li key={source}>
              <button className="link" disabled={busy} onClick={() => open(source)}>
                {plainSource(source)}
              </button>
              <small>{count(skills, "skill")}</small>
              <button
                className="link"
                disabled={busy}
                aria-label={`Forget ${plainSource(source)}`}
                onClick={() => forget(source)}
              >
                Forget
              </button>
            </li>
          ))}
        </ul>
      </aside>

      <section aria-label="Skills">
        <form onSubmit={submitSearch} className="pair">
          <input
            type="search"
            aria-label="Search your sources"
            placeholder={sources.length > 0 ? "Search your sources" : "Add a source first, then search it"}
            value={words}
            disabled={sources.length === 0}
            onChange={(event) => setWords(event.target.value)}
          />
          <button disabled={busy || !words.trim()}>Search</button>
        </form>
        <fieldset>
          <legend>Install for</legend>
          {overview.agents
            .filter((agent) => agent.found || agents.includes(agent.id))
            .map((agent) => (
              <label key={agent.id}>
                <input
                  type="checkbox"
                  checked={agents.includes(agent.id)}
                  onChange={(event) =>
                    setAgents(
                      event.target.checked ? [...agents, agent.id] : agents.filter((id) => id !== agent.id),
                    )
                  }
                />
                {agent.name}
              </label>
            ))}
          {found.length === 0 && <p>No agent was found on this computer.</p>}
        </fieldset>
        {offers?.length === 0 && <p className="empty">Nothing found. Try fewer or other words.</p>}
        <ul className="offers">
          {offers?.map((offer) => {
            const here = installed.get(offer.name) === offer.source;
            return (
              <li key={`${offer.source} ${offer.path}`}>
                <div>
                  <b>{offer.name}</b> <small>{plainSource(offer.source)}</small>
                  <p>{offer.description}</p>
                </div>
                <button
                  disabled={busy || here || agents.length === 0}
                  aria-label={here ? `${offer.name} is installed` : `Install ${offer.name}`}
                  onClick={() =>
                    request({ kind: "install", source: offer.source, skills: [offer.path || offer.name], agents })
                  }
                >
                  {here ? "Installed" : "Install"}
                </button>
              </li>
            );
          })}
        </ul>
      </section>
    </div>
  );
}
