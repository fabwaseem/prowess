// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { AiBrain01Icon, Plug01Icon, Search01Icon } from "@hugeicons/core-free-icons";
import type { Relation } from "../bindings";
import { Icon } from "./Icon";

const WHY: Record<string, string> = {
  inside: "The server is a program inside the skill",
  "same-name": "They have the same name",
  calls: "The skill tells agents to use the server",
};

interface Props {
  relations: Relation[];
  /** Which side is shown. */
  what: "server" | "skill";
  show: (name: string) => void;
  /** Looks for a server that is missing. */
  find?: (name: string) => void;
}

export function WorksWith({ relations, what, show, find }: Props) {
  if (relations.length === 0) return null;
  return (
    <section className="works-with">
      <h3>{what === "server" ? "Works with these MCP servers" : "Skills that use it"}</h3>
      <ul>
        {relations.map((relation) => {
          const name = relation[what];
          const { missing } = relation;
          return (
            <li key={name}>
              <Icon of={what === "server" ? Plug01Icon : AiBrain01Icon} size={17} />
              <div>
                <b>{name}</b>
                <small>{missing ? "No agent has it, so parts of the skill cannot work" : WHY[relation.why]}</small>
              </div>
              {missing && find ? (
                <button aria-label={`Find ${name}`} onClick={() => find(name)}>
                  <Icon of={Search01Icon} size={14} />
                  Find it
                </button>
              ) : (
                <button aria-label={`Show ${name}`} onClick={() => show(name)}>
                  Show
                </button>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
