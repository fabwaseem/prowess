// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { SparklesIcon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { api, type Run } from "../api";
import type { Recommended as One } from "../bindings";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";

const KINDS: Record<string, string> = { skill: "Skill", server: "MCP server", plugin: "Plugin" };

interface Props {
  run: Run;
  busy: boolean;
  look: (kind: string, search: string) => void;
}

/** What others use for the things this project is built with. Asked for by hand, because it needs the public lists. */
export function Recommended({ run, busy, look }: Props) {
  const [found, setFound] = useState<One[]>();
  return (
    <section className="recommended">
      <h2>What fits this project</h2>
      {!found ? (
        <>
          <p className="soft">
            Looks at which packages the project uses, and for skills, servers and plugins with their names. Nothing about the project leaves
            this computer.
          </p>
          <button disabled={busy} onClick={() => void run("Looking for what fits", async () => setFound(await api.recommend()))}>
            <Icon of={SparklesIcon} size={16} />
            Find something
          </button>
        </>
      ) : found.length === 0 ? (
        <p className="nothing">Nothing in the project's files names something that Prowess knows, or you have it all.</p>
      ) : (
        <>
          <p className="soft">Chosen by name and by how many use it, not by quality.</p>
          {found.map((one) => (
            <div key={one.technology}>
              <h3>
                {one.technology} <span className="soft">because of {one.evidence}</span>
              </h3>
              <ul className="wanted">
                {one.things.map((thing) => (
                  <li key={thing.kind + thing.search}>
                    <Glyph name={thing.name} />
                    <div>
                      <b>{thing.name}</b>
                      <small>{thing.about}</small>
                    </div>
                    <span className="tag">{KINDS[thing.kind]}</span>
                    <button aria-label={`Look at ${thing.name}`} onClick={() => look(thing.kind, thing.search)}>
                      Look
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </>
      )}
    </section>
  );
}
