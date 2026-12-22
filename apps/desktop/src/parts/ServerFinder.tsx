import { ArrowLeft01Icon, Add01Icon, Search01Icon, Tick02Icon } from "@hugeicons/core-free-icons";
import { type FormEvent, useCallback, useEffect, useState } from "react";
import { api, count, type Run } from "../api";
import type { ServerDraft, ServerOffer, ServerRow } from "../bindings";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";
import type { Wanted } from "./ServerForm";

/** Words that find something. No recommendation of what they find. */
const EXAMPLES = ["github", "postgres", "browser", "filesystem", "notion", "slack"];
const LEAST = 3;

interface Props {
  busy: boolean;
  run: Run;
  choose: (wanted: Wanted) => void;
  back: () => void;
  known: ServerRow[];
  /** What to search for at once. */
  start: string;
}

export function ServerFinder({ busy, run, choose, back, known, start }: Props) {
  const [words, setWords] = useState(start);
  const [found, setFound] = useState<{ words: string; offers: ServerOffer[] }>();
  const [text, setText] = useState("");
  const [drafts, setDrafts] = useState<ServerDraft[]>([]);
  const names = new Set(known.map((server) => server.name));

  const search = useCallback(
    (wanted: string) =>
      void run("Asking the MCP registry", async () => setFound({ words: wanted, offers: await api.searchServers(wanted) })),
    [run],
  );
  useEffect(() => {
    if (start.length >= LEAST) search(start);
  }, [start, search]);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (words.trim().length >= LEAST) search(words.trim());
  };
  const read = (event: FormEvent) => {
    event.preventDefault();
    void run("Reading it", async () => {
      setDrafts([]);
      const all = await api.understandServer(text);
      if (all.length === 1) choose({ text, index: 0, draft: all[0]! });
      else setDrafts(all);
    });
  };
  return (
    <div className="page finder">
      <div className="page-head">
        <div>
          <h1>Add a server</h1>
          <p className="soft">Search the public MCP registry, or paste what a server's instructions say.</p>
        </div>
        <button onClick={back}>
          <Icon of={ArrowLeft01Icon} size={15} />
          Your servers
        </button>
      </div>
      <form className="search" onSubmit={submit}>
        <Icon of={Search01Icon} size={22} />
        <input
          type="search"
          autoFocus
          aria-label="Search the MCP registry"
          placeholder="What should your agents be able to use?"
          value={words}
          onChange={(event) => setWords(event.target.value)}
        />
        <button className="primary" disabled={busy || words.trim().length < LEAST}>
          Search
        </button>
      </form>

      {found ? (
        <>
          <div className="results-head">
            <button
              className="ghost"
              onClick={() => {
                setFound(undefined);
                setWords("");
              }}
            >
              <Icon of={ArrowLeft01Icon} />
              Back
            </button>
            <h2>“{found.words}”</h2>
            <span className="soft">{count(found.offers.length, "server")}</span>
          </div>
          {found.offers.length === 0 && (
            <p className="nothing">Nothing found. The registry only looks at names, so try one short word.</p>
          )}
          <ul className="offers">
            {found.offers.map((offer) => {
              const none = offer.ways.length === 0;
              return (
                <li key={offer.name}>
                  <Glyph name={offer.shortName} size={40} />
                  <h3>
                    <button disabled={none} aria-label={`Add ${offer.name}`} onClick={() => choose({ offer })}>
                      {offer.shortName}
                    </button>
                    <span className="publisher">{offer.name.split("/")[0]}</span>
                    {offer.deprecated && <span className="tag bad">Deprecated</span>}
                    {names.has(offer.shortName) && (
                      <span className="tag new">
                        <Icon of={Tick02Icon} size={12} />
                        You have one called this
                      </span>
                    )}
                  </h3>
                  <p title={offer.description}>{offer.description}</p>
                  <button disabled={busy || none} title={none ? "It has to be set up by hand" : undefined} aria-hidden={!none || undefined} tabIndex={-1} onClick={() => choose({ offer })}>
                    <Icon of={Add01Icon} />
                    {none ? "By hand only" : "Add"}
                  </button>
                </li>
              );
            })}
          </ul>
          <p className="soft footnote">
            From the official MCP registry. Anyone can publish there: a name proves who published a server, not that it
            is good.
          </p>
        </>
      ) : (
        <>
          <ul className="examples">
            {EXAMPLES.map((word) => (
              <li key={word}>
                <button
                  disabled={busy}
                  onClick={() => {
                    setWords(word);
                    search(word);
                  }}
                >
                  {word}
                </button>
              </li>
            ))}
          </ul>
          <form className="paste" onSubmit={read}>
            <h2>
              <label htmlFor="pasted">From its instructions</label>
            </h2>
            <p className="soft">
              Paste the settings, the command or the address from a server's page. It does not matter which agent they
              are written for.
            </p>
            <textarea
              id="pasted"
              rows={7}
              spellCheck={false}
              value={text}
              placeholder={'{\n  "mcpServers": {\n    "example": { "command": "npx", "args": ["-y", "example-server"] }\n  }\n}'}
              onChange={(event) => {
                setText(event.target.value);
                setDrafts([]);
              }}
            />
            <button disabled={busy || !text.trim()}>Continue</button>
          </form>
          {drafts.length > 0 && (
            <>
              <h2>Which one?</h2>
              <ul className="offers">
                {drafts.map((draft, index) => (
                  <li key={index}>
                    <Glyph name={draft.name || "mcp"} size={40} />
                    <h3>
                      <button aria-label={`Add ${draft.name}`} onClick={() => choose({ text, index, draft })}>
                        {draft.name}
                      </button>
                    </h3>
                    <p className="mono">{draft.what}</p>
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
