// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { REPOSITORY } from "../lib/release";
import css from "./Questions.module.css";

const QUESTIONS = [
  ["What is the difference between a skill, a server and a plugin?", "A skill is a folder of instructions. An MCP server is a program or online service that an agent uses as a tool. A plugin is a package for one agent that can hold both, plus commands and hooks."],
  ["I already have skills installed. What happens to them?", "They show up as they are. The app takes over a skill by itself only when it is exactly what its source has, so that it can update it. You can turn that off."],
  ["Can Prowess undo a plugin?", "No. The agent installs plugins with its own command, so you remove them instead. Undo works for skills and MCP servers."],
  ["What does it send over the internet?", "No usage data. It fetches the public lists, the sources you use and new versions of itself. Searches run on your computer."],
  ["May I use it at work?", "Yes, for free. If you share it, or run a changed version as an online service, the AGPL-3.0 asks you to pass on the source code."],
];

export function Questions() {
  return (
    <section id="questions" className="section" aria-labelledby="questions-title">
      <div className={`wrap ${css.split}`}>
        <div className={css.head}>
          <h2 id="questions-title">Common questions</h2>
          <p className="lead">Something else, or something broken?</p>
          <a className="link" href={`${REPOSITORY}/issues`}>Open an issue on GitHub</a>
        </div>
        <div>
          {QUESTIONS.map(([question, answer]) => (
            <div key={question} className={css.one}><h3>{question}</h3><p>{answer}</p></div>
          ))}
        </div>
      </div>
    </section>
  );
}
