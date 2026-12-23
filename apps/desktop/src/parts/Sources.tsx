// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Delete02Icon, Folder01Icon, GithubIcon, Globe02Icon } from "@hugeicons/core-free-icons";
import { type FormEvent, useState } from "react";
import { count, plainSource } from "../api";
import type { Source } from "../bindings";
import { Icon } from "./Icon";

export const sourceIcon = (source: string) =>
  source.startsWith("web:") ? Globe02Icon : source.startsWith("path:") ? Folder01Icon : GithubIcon;

interface Props {
  sources: Source[];
  busy: boolean;
  open: (source: string) => void;
  forget: (source: string) => void;
}

/** Repositories and websites that the search looks in, next to the popular skills. */
export function Sources({ sources, busy, open, forget }: Props) {
  const [address, setAddress] = useState("");
  const add = (event: FormEvent) => {
    event.preventDefault();
    if (address.trim()) open(address.trim());
  };
  return (
    <ul className="sources">
      {sources.map(({ source, skills }) => (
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
  );
}
