// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { createContext, type ReactNode, useContext, useEffect, useMemo, useState } from "react";
import { api, type Run } from "./api";
import type { LabelView } from "./bindings";

type Kind = "skill" | "server" | "plugin";
export type Thing = { kind: Kind; name: string; agent: string | null };
type Said = Pick<LabelView, "favourite" | "tags" | "note">;

const NOTHING: Said = { favourite: false, tags: [], note: "" };
const keyOf = ({ kind, name, agent }: { kind: string; name: string; agent: string | null }) => JSON.stringify([kind, name, agent]);

interface Labels {
  of: (thing: Thing) => Said;
  /** Every tag that is used, also for other kinds. */
  tags: string[];
  save: (thing: Thing, change: Partial<Said>) => void;
}

const Context = createContext<Labels>({ of: () => NOTHING, tags: [], save: () => undefined });
export const useLabels = () => useContext(Context);

/** The user's favourites, tags and notes, for every list and panel. */
export function LabelsProvider({ reads, run, children }: { reads: number; run: Run; children: ReactNode }) {
  const [all, setAll] = useState<LabelView[]>([]);
  useEffect(() => {
    let current = true;
    // Without them everything else still works.
    api.labels().then((found) => current && setAll(found ?? []), () => undefined);
    return () => {
      current = false;
    };
  }, [reads]);
  const labels = useMemo<Labels>(() => {
    const known = new Map(all.map((label) => [keyOf(label.thing), label]));
    const of = (thing: Thing) => known.get(keyOf(thing)) ?? NOTHING;
    return {
      of,
      tags: [...new Set(all.flatMap((label) => label.tags))].sort(),
      save: (thing, change) =>
        void run("Saving", async () => {
          const { favourite, tags, note } = of(thing);
          const kept = await api.setLabel({ thing: { ...thing, on: null }, favourite, tags, note, ...change });
          setAll((before) => [...before.filter((label) => keyOf(label.thing) !== keyOf(thing)), kept]);
        }),
    };
  }, [all, run]);
  return <Context value={labels}>{children}</Context>;
}

/** Which are listed, by what the user said about them. */
export type Wanted = undefined | { tag?: string };
export function useWanted(thing: (name: string, agent: string | null) => Thing) {
  const labels = useLabels();
  const [wanted, setWanted] = useState<Wanted>();
  const fits = (name: string, agent: string | null = null) => {
    if (!wanted) return true;
    const said = labels.of(thing(name, agent));
    return wanted.tag ? said.tags.includes(wanted.tag) : said.favourite;
  };
  const words = (name: string, agent: string | null = null) => {
    const said = labels.of(thing(name, agent));
    return `${said.tags.join(" ")} ${said.note}`;
  };
  return { wanted, setWanted, fits, words };
}
