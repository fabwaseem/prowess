// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { type FormEvent, useState } from "react";
import type { AgentRow, ServerDraft, ServerOffer, ServerRequest } from "../bindings";
import { Dialog } from "./Dialog";
import { Glyph } from "./Glyph";
import { AgentIcon } from "./Icon";
import { ServerAnswers } from "./ServerAnswers";
import { ServerWhat } from "./ServerWhat";

/** The rule that all agents have in common. */
const NAME = /^[A-Za-z0-9._-]{1,64}$/;

export type Wanted = { offer: ServerOffer } | { text: string; index: number; draft: ServerDraft };

interface Props {
  wanted: Wanted;
  agents: AgentRow[];
  /** Chosen at first, by id. */
  start: string[];
  plan: (request: ServerRequest) => void;
  close: () => void;
}

/** Everything a new server needs before a plan can be made. */
export function ServerForm({ wanted, agents, start, plan, close }: Props) {
  const offer = "offer" in wanted ? wanted.offer : undefined;
  const draft = "draft" in wanted ? wanted.draft : undefined;
  const [name, setName] = useState(offer?.shortName ?? draft?.name ?? "");
  const [way, setWay] = useState(0);
  const [answers, setAnswers] = useState<Record<string, string>>({});
  const [chosen, setChosen] = useState(start.filter((id) => agents.some((agent) => agent.id === id)));
  const wrong = name !== "" && !NAME.test(name);
  const picked = offer?.ways[way];

  const submit = (event: FormEvent, leave: () => void) => {
    event.preventDefault();
    leave();
    if ("offer" in wanted) plan({ kind: "offer", offer: wanted.offer.name, way, answers, name, agents: chosen });
    else plan({ kind: "pasted", text: wanted.text, index: wanted.index, name, agents: chosen });
  };
  return (
    <Dialog title={offer ? `Add ${offer.shortName}` : "Add this server"} close={close}>
      {(leave) => (
        <form className="create server-form" onSubmit={(event) => submit(event, leave)}>
          <div className="create-fields">
            <div className="offer-head">
              <Glyph name={name || "mcp"} size={44} />
              <div>
                {offer && (
                  <>
                    <p>{offer.description}</p>
                    <p className="soft">
                      {offer.name} {offer.version}
                    </p>
                    {offer.address && <p className="soft address">{offer.address}</p>}
                  </>
                )}
                {draft && <ServerWhat what={draft.what} values={draft.values} />}
              </div>
            </div>
            {offer?.deprecated && <p className="hint bad">Its publisher no longer recommends it.</p>}

            {offer && offer.ways.length > 1 && (
              <fieldset className="ways">
                <legend>How to run it</legend>
                {offer.ways.map((one, index) => (
                  <label key={one.what}>
                    <input
                      type="radio"
                      name="way"
                      checked={way === index}
                      onChange={() => {
                        setWay(index);
                        setAnswers({});
                      }}
                    />
                    <span>
                      <code>{one.what}</code>
                      <small>{one.local ? "On this computer" : "At its publisher"}</small>
                    </span>
                  </label>
                ))}
              </fieldset>
            )}
            {offer?.ways.length === 1 && <ServerWhat what={offer.ways[0]!.what} values={[]} />}
            {picked && (
              <ServerAnswers
                key={way}
                fields={picked.fields}
                answers={answers}
                change={(key, answer) => setAnswers({ ...answers, [key]: answer })}
              />
            )}

            <fieldset className="for-agents">
              <legend>For these agents</legend>
              {agents.map((agent) => (
                <label key={agent.id} className="pick">
                  <input
                    type="checkbox"
                    checked={chosen.includes(agent.id)}
                    onChange={(event) =>
                      setChosen(event.target.checked ? [...chosen, agent.id] : chosen.filter((id) => id !== agent.id))
                    }
                  />
                  <AgentIcon id={agent.id} size={16} />
                  {agent.name}
                </label>
              ))}
              {agents.length === 0 && <span className="soft">No agent on this computer can have servers here.</span>}
            </fieldset>

            <div className="answer">
              <label htmlFor="server-name">Name</label>
              <input
                id="server-name"
                value={name}
                spellCheck={false}
                aria-invalid={wrong || undefined}
                aria-describedby="server-name-rule"
                onChange={(event) => setName(event.target.value.replace(/\s+/g, "-"))}
              />
              <small id="server-name-rule" className={wrong ? "bad" : "soft"}>
                What the agents call it. Letters, digits, dots, hyphens and underscores.
              </small>
            </div>
          </div>
          <footer>
            <span className="soft">You see every change before it is made.</span>
            <button type="button" onClick={leave}>
              Cancel
            </button>
            <button className="primary" disabled={!NAME.test(name) || chosen.length === 0}>
              Continue
            </button>
          </footer>
        </form>
      )}
    </Dialog>
  );
}
