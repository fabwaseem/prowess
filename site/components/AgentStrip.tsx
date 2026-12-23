// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { AGENTS } from "../lib/agents";
import css from "./AgentStrip.module.css";
import { Logo } from "./Icon";

/** Moves until the button under the demo stops it, or a mouse lies on it. */
export function AgentStrip() {
  return (
    <div className={css.strip} aria-hidden="true">
      {[0, 1].map((copy) => (
        <ul key={copy}>
          {AGENTS.map(({ id, name }) => <li key={id}><Logo id={id} size={26} />{name}</li>)}
        </ul>
      ))}
    </div>
  );
}
