// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { FOUNDER } from "../lib/founder";
import { REPOSITORY } from "../lib/release";
import { DotWord } from "./DotWord";
import { DownloadButton } from "./DownloadButton";
import css from "./Footer.module.css";

const file = (path: string) => `${REPOSITORY}/blob/main/${path}`;
const PLACES: [string, [string, string][]][] = [
  ["Product", [["Overview", "/#reach"], ["Safety", "/#safety"], ["Agents", "/#agents"], ["Download", "/#download"]]],
  ["Documentation", [["First steps", "/docs/first-steps"], ["Write a skill", "/docs/write-a-skill"], ["Commands", "/docs/commands"], ["Security", "/docs/security"], ["Changelog", file("CHANGELOG.md")]]],
  ["Project", [["Source code", REPOSITORY], ["Issues", `${REPOSITORY}/issues`], ["Contributing", file("CONTRIBUTING.md")], ["Founder", "/#founder"]]],
];

export function Footer() {
  return (
    <footer className={`${css.footer} dark`}>
      <div className="wrap">
        <div className={css.close}>
          <h2>Set up all your agents from one place</h2>
          <DownloadButton />
        </div>
        <DotWord word="Prowess" className={css.word} />
        <div className={css.places}>
          <p className="lead">Skills, MCP servers and plugins for AI coding agents.</p>
          {PLACES.map(([name, links]) => (
            <div key={name}>
              <h3>{name}</h3>
              <ul>{links.map(([text, to]) => <li key={text}><a href={to}>{text}</a></li>)}</ul>
            </div>
          ))}
        </div>
        <div className={`${css.legal} small`}>
          <span>© 2026 <a href={FOUNDER.site}>{FOUNDER.name}</a>. <a href={file("LICENSE")}>AGPL-3.0</a></span>
          <span>Product names and logos are trademarks of their owners.</span>
        </div>
      </div>
    </footer>
  );
}
