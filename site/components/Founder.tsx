// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import Image from "next/image";
import { FOUNDER } from "../lib/founder";
import css from "./Founder.module.css";

export function Founder() {
  return (
    <section id="founder" className={css.founder} aria-labelledby="founder-title">
      <div className={`wrap ${css.row}`}>
        <Image className={css.mark} src="/img/founder.webp" alt="" width={160} height={160} quality={90} />
        <div>
          <h2 id="founder-title">Founded and built by {FOUNDER.name}</h2>
          <p className="lead">{FOUNDER.work} in {FOUNDER.place}, working on AI agents, MCP servers and web products.</p>
          <ul className={css.links}>
            <li><a className="button" href={FOUNDER.site}>Visit fabwaseem.com</a></li>
            {FOUNDER.links.map(([name, to]) => <li key={name}><a className="link" href={to} rel="me">{name}</a></li>)}
          </ul>
        </div>
      </div>
    </section>
  );
}
