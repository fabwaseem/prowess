// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { FloppyDiskIcon } from "@hugeicons/core-free-icons";
import { type FormEvent, useState } from "react";
import { count } from "../api";
import type { AgentRow, MemberView, SetView } from "../bindings";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";
import { AgentIcon } from "./Icon";

export const memberKey = ({ kind, name, agent }: MemberView) => `${kind} ${agent ?? ""} ${name}`;
/** The marketplace of a plugin says little about it. */
export const shortName = ({ kind, name }: MemberView) => (kind === "plugin" ? name.replace(/@[^@]*$/, "") : name);

const KINDS = [
  { kind: "skill", title: "Skills" },
  { kind: "server", title: "MCP servers" },
  { kind: "plugin", title: "Plugins" },
];

interface Props {
  /** The one to change. */
  set?: SetView;
  choices: MemberView[];
  agents: AgentRow[];
  save: (name: string, members: MemberView[]) => void;
  close: () => void;
}

/** What a set is called and what is in it. */
export function SetForm({ set, choices, agents, save, close }: Props) {
  const [name, setName] = useState(set?.name ?? "");
  const [words, setWords] = useState("");
  const [chosen, setChosen] = useState(() => new Set(set?.members.map(memberKey)));
  const gone = set?.members.filter((one) => one.on === null) ?? [];
  const all = [...choices, ...gone];
  const flip = (key: string) => {
    const next = new Set(chosen);
    if (!next.delete(key)) next.add(key);
    setChosen(next);
  };
  const wanted = words.trim().toLowerCase();
  const shown = all.filter((one) => one.name.toLowerCase().includes(wanted));
  return (
    <Dialog wide title={set ? `Change ${set.name}` : "New set"} close={close}>
      {(leave) => (
        <form
          className="set-form"
          onSubmit={(event: FormEvent) => {
            event.preventDefault();
            leave();
            save(name.trim(), all.filter((one) => chosen.has(memberKey(one))));
          }}
        >
          <div className="set-top">
            <label>
              Name
              <input value={name} maxLength={40} placeholder="Writing" onChange={(event) => setName(event.target.value)} />
            </label>
            <label>
              Find
              <input type="search" value={words} placeholder="Part of a name" onChange={(event) => setWords(event.target.value)} />
            </label>
            <button type="button" onClick={() => setChosen(new Set(choices.filter((one) => one.on).map(memberKey)))}>
              Choose all that are on
            </button>
          </div>
          <div className="set-columns">
            {KINDS.map(({ kind, title }) => {
              const of = shown.filter((one) => one.kind === kind);
              return (
                <fieldset key={kind}>
                  <legend>{title}</legend>
                  {of.length === 0 && <p className="soft">{wanted ? "None with this name" : "None installed"}</p>}
                  {of.map((one) => {
                    const key = memberKey(one);
                    return (
                      <label key={key} title={one.name}>
                        <input type="checkbox" checked={chosen.has(key)} onChange={() => flip(key)} />
                        <span>{shortName(one)}</span>
                        {one.agent && (
                          <span role="img" aria-label={agents.find((agent) => agent.id === one.agent)?.name ?? one.agent}>
                            <AgentIcon id={one.agent} size={14} />
                          </span>
                        )}
                        {one.on === null && <span className="tag">Not installed</span>}
                      </label>
                    );
                  })}
                </fieldset>
              );
            })}
          </div>
          <footer>
            <span className="soft">{count(chosen.size, "thing")} chosen. Saving turns nothing on or off.</span>
            <button type="button" onClick={leave}>
              Cancel
            </button>
            <button className="primary" disabled={!name.trim() || chosen.size === 0}>
              <Icon of={FloppyDiskIcon} />
              Save
            </button>
          </footer>
        </form>
      )}
    </Dialog>
  );
}
