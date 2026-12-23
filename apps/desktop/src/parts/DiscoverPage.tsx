// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { type ReactNode, useEffect, useRef } from "react";
import { count } from "../api";
import { Endless } from "./Endless";
import { Icon } from "./Icon";
import { Notice } from "./Notice";

interface Props {
  title: string;
  /** What is listed, such as `skill`. */
  what: string;
  /** How many there are, once that is known. */
  sizes?: { fitting: number; all?: number };
  /** The rest of the list is being fetched. */
  coming?: boolean;
  words: string;
  setWords: (words: string) => void;
  placeholder: string;
  tools?: ReactNode;
  filters: ReactNode;
  /** Changes with every choice. A new one starts at the top. */
  choice: string;
  problems: string[];
  again: () => void;
  /** The newest list could not be had. */
  late?: string;
  /** Between the filters and the list. */
  before?: ReactNode;
  children: ReactNode;
  /** How many are on the page. */
  shown: number;
  done: boolean;
  more: () => void;
  reset: () => void;
  footnote: ReactNode;
}

/** The same page for everything that can be found. */
export function DiscoverPage(props: Props) {
  const { title, what, sizes, coming, words, setWords, placeholder, tools, filters, choice, problems, again, late, before, children, shown, done, more, reset, footnote } = props;
  const top = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (top.current && top.current.getBoundingClientRect().top < 0) top.current.scrollIntoView();
  }, [choice]);
  const all = sizes?.all ?? sizes?.fitting ?? 0;
  return (
    <div className="page discover">
      <div className="page-head">
        <div>
          <h1>{title}</h1>
          <p className="soft">
            {!sizes
              ? problems.length === 0 && `Getting the list of ${what}s…`
              : sizes.fitting === all
                ? count(all, what)
                : `${sizes.fitting.toLocaleString()} of ${count(all, what)}`}
            {coming && !late && ". The rest of the list is on its way."}
          </p>
        </div>
        <div className="tools">
          <label className="field wide">
            <Icon of={Search01Icon} size={15} />
            <input
              id="filter"
              type="search"
              aria-label={`Search ${what}s`}
              placeholder={placeholder}
              value={words}
              onChange={(event) => setWords(event.target.value)}
            />
          </label>
          {tools}
        </div>
      </div>
      <div ref={top} className="narrow-top" />
      <div className="narrow">{filters}</div>
      {problems.length > 0 && (
        <div className="library-note">
          <Notice icon={Alert02Icon} title="Something could not be loaded" lines={problems} />
          <button onClick={again}>Try again</button>
        </div>
      )}
      {late && (
        <div className="library-note">
          <Notice icon={Alert02Icon} title="This list is not complete" lines={[`The newest one could not be loaded: ${late}`]} />
        </div>
      )}
      {before}
      {!sizes && problems.length === 0 && <p className="nothing">Getting the list. The first time takes a moment.</p>}
      {children}
      {sizes && !done && <Endless shown={shown} more={more} />}
      {sizes?.fitting === 0 && problems.length === 0 && (
        <div className="nothing">
          <p>No {what} matches.</p>
          <button onClick={reset}>Show all</button>
        </div>
      )}
      {sizes && done && sizes.fitting > 0 && <div className="soft footnote">{footnote}</div>}
    </div>
  );
}

interface SortProps<T extends string> {
  orders: Record<T, string>;
  order: T;
  setOrder: (order: T) => void;
}

export function SortBy<T extends string>({ orders, order, setOrder }: SortProps<T>) {
  return (
    <label className="sort">
      <span>Sort by</span>
      <select value={order} onChange={(event) => setOrder(event.target.value as T)}>
        {Object.entries<string>(orders).map(([id, label]) => (
          <option key={id} value={id}>
            {label}
          </option>
        ))}
      </select>
    </label>
  );
}

interface LimitsProps<T extends string> {
  limits: Record<T, { label: string; title: string }>;
  chosen: ReadonlySet<T>;
  choose: (chosen: ReadonlySet<T>) => void;
}

/** Conditions that can be ticked. */
export function Limits<T extends string>({ limits, chosen, choose }: LimitsProps<T>) {
  const toggle = (limit: T) => {
    const next = new Set(chosen);
    if (!next.delete(limit)) next.add(limit);
    choose(next);
  };
  return (Object.keys(limits) as T[]).map((limit) => (
    <label key={limit} className="pick" title={limits[limit].title}>
      <input type="checkbox" checked={chosen.has(limit)} onChange={() => toggle(limit)} />
      {limits[limit].label}
    </label>
  ));
}
