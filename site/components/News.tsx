// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { type Changes, REPOSITORY, type Release } from "../lib/release";
import css from "./News.module.css";

/** The first sentence, or the first part of a sentence that ends in a list. */
const short = (item: string) => item.match(/^.*?(?:\.(?=\s|$)|:(?=\s))/)?.[0].replace(/:$/, ".") ?? item;

/** From the changelog of the newest release, so it never needs an edit here. */
export function News({ release, changes }: { release: Release; changes: Changes }) {
  const day = release.date && new Date(release.date).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  return (
    <section id="news" className={css.news} aria-labelledby="news-title">
      <div className="wrap">
        <div className={css.head}>
          <h2 id="news-title">New in version {release.version}</h2>
          <p className="lead">{day && <>Released on {day}. </>}<a className="link" href={`${REPOSITORY}/blob/main/CHANGELOG.md`}>Read all changes</a></p>
        </div>
        <div className={css.parts}>
          {changes.map(({ title, items }) => (
            <div key={title}>
              <h3>{title}</h3>
              <ul>{items.slice(0, 4).map((item) => <li key={item}>{short(item)}</li>)}</ul>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
