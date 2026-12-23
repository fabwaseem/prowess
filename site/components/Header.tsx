// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { REPOSITORY } from "../lib/release";
import { DownloadButton } from "./DownloadButton";
import css from "./Header.module.css";
import { Palette } from "./Palette";

export function Header() {
  return (
    <header className={css.header}>
      <div>
        <a className={css.name} href="#main"><img src="/mark.svg" alt="" width={34} height={34} />Prowess</a>
        <nav aria-label="Main">
          <a href="#reach">Overview</a>
          <a href="#safety">Safety</a>
          <a href="#terminal">Terminal</a>
          <a href="#agents">Agents</a>
          <a href={REPOSITORY}>GitHub</a>
        </nav>
        <Palette />
        <DownloadButton short />
      </div>
    </header>
  );
}
