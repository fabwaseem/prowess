// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, CheckmarkCircle02Icon, TestTube01Icon } from "@hugeicons/core-free-icons";
import { count } from "../api";
import type { ServedSkillView, ServerHolder, ToolChangeView, TrialView } from "../bindings";
import type { Trials } from "../useTrials";
import { Lines } from "./Compare";
import { Findings, Words } from "./Findings";
import { Icon } from "./Icon";
import { Markdown } from "./Markdown";

interface Props {
  name: string;
  copy: ServerHolder;
  trials: Trials;
}

const CHANGES: Record<string, string> = { new: "New", changed: "Changed", unknown: "Changes each time" };

/** Whether a server works, and what it brings. */
export function ServerTrial({ name, copy, trials }: Props) {
  const tried = trials.of(name, copy);
  const result = tried?.result;
  return (
    <div className="trial" aria-live="polite">
      <button disabled={tried?.running} onClick={() => trials.ask(name, copy)}>
        {tried?.running ? <i className="spinner" /> : <Icon of={TestTube01Icon} size={15} />}
        {tried?.running ? "Testing…" : result || tried?.error ? "Test again" : "Test it"}
      </button>
      {tried?.running && <p className="soft">This can take a minute if a program has to be downloaded first.</p>}
      {tried?.error && <p className="hint bad">{tried.error}</p>}
      {result && <Result of={result} name={name} blockingRule={tried.blockingRule} />}
    </div>
  );
}

function Result({ of: result, name, blockingRule }: { of: TrialView; name: string; blockingRule: string | null }) {
  const { skills } = result;
  return (
    <>
      {result.works ? (
        <p className="clear">
          <Icon of={CheckmarkCircle02Icon} size={16} />
          <span>
            It works. {result.version && `Version ${result.version}. `}
            <small className="soft">Answered in {result.seconds.toFixed(1)} s</small>
          </span>
        </p>
      ) : (
        <div className="trouble" data-waiting={result.waiting || undefined}>
          <Icon of={Alert02Icon} size={16} />
          <div>
            <b>{result.waiting ? "Not ready yet" : "It does not work"}</b>
            <p>
              {result.trouble!.charAt(0).toUpperCase() + result.trouble!.slice(1)}. {result.advice}
            </p>
            {result.said && <pre aria-label="The last it wrote">{result.said}</pre>}
          </div>
        </div>
      )}
      {result.tools.length > 0 && (
        <details>
          <summary>
            {count(result.tools.length, "tool")}
            <small className="soft" title="A rough estimate. Some agents load only what they need.">
              up to about {result.tokens.toLocaleString("en")} tokens
            </small>
          </summary>
          <ul className="tools-list">
            {result.tools.map((tool, index) => (
              <li key={index}>
                <b>{tool.name}</b>
                <small className="soft">{tool.tokens.toLocaleString("en")}</small>
                <p>{tool.description}</p>
              </li>
            ))}
          </ul>
        </details>
      )}
      {result.changedTools.length > 0 && <ChangedTools of={result.changedTools} since={day(result.before)} />}
      {result.instructions && (
        <details>
          <summary>What it tells every agent</summary>
          <p className="told">{result.instructions}</p>
        </details>
      )}
      {result.findings.length > 0 && <Findings of={result.findings} label={`Findings in what ${name} says`} />}
      {skills && (
        <section>
          <h3 className="panel-title">
            {skills.length > 0 ? `Brings ${count(skills.length, "skill")}` : "Brings no skills now"}
          </h3>
          {skills.map((skill) => (
            <Served key={skill.uri} skill={skill} />
          ))}
          {result.gone.length > 0 && (
            <p className="soft">No longer there since {day(result.before)}: {result.gone.join(", ")}</p>
          )}
          {skills.length > 0 && (
            <p className="soft">
              They come from the server and can change at any time. Test it again to see what changed.
              {blockingRule && (
                <>
                  {" "}
                  To keep Claude Code from using them, add <code>{blockingRule}</code> to <code>permissions.deny</code>{" "}
                  in its settings.
                </>
              )}
            </p>
          )}
        </section>
      )}
      {result.notes.map((note) => (
        <p key={note} className="soft">
          {note}
        </p>
      ))}
    </>
  );
}

const day = (seconds: number | null) => (seconds ? new Date(seconds * 1000).toLocaleDateString() : "the last test");

const KINDS: Record<string, string> = { new: "New", gone: "Gone", changed: "Changed" };

/** An agent follows these texts, so another text can make it another server. */
function ChangedTools({ of, since }: { of: ToolChangeView[]; since: string }) {
  return (
    <section>
      <h3 className="panel-title">Not as it was on {since}</h3>
      {of.map(({ tool, kind, lines }) => (
        <details key={tool} open={kind === "changed" || undefined}>
          <summary>
            {tool ?? "What it tells every agent"}
            <span className={kind === "changed" ? "tag warn" : "tag"}>{KINDS[kind]}</span>
          </summary>
          <Lines of={lines} label={`What changed in ${tool ?? "what it tells every agent"}`} />
        </details>
      ))}
      <p className="soft">Agents follow these texts. If you did not expect a change, read it before you go on using this server.</p>
    </section>
  );
}

function Served({ skill }: { skill: ServedSkillView }) {
  const worst = skill.findings.some(({ severity }) => severity === "critical" || severity === "high");
  return (
    <details>
      <summary>
        {skill.name}
        {skill.change && <span className={skill.change === "new" ? "tag new" : "tag warn"}>{CHANGES[skill.change]}</span>}
        {(worst || skill.problems.length > 0) && <span className="tag bad">Look at this</span>}
      </summary>
      <p>{skill.description}</p>
      {skill.problems.length > 0 && (
        <ul className="hint bad">
          {skill.problems.map((problem) => (
            <li key={problem}>
              <Words of={problem} />
            </li>
          ))}
        </ul>
      )}
      {skill.findings.length > 0 ? (
        <Findings of={skill.findings} label={`Findings in ${skill.name}`} />
      ) : (
        skill.files > 0 && <p className="soft">No known danger signs. That does not prove it is safe.</p>
      )}
      {skill.text && (
        <div className="served-text">
          <Markdown text={skill.text} />
        </div>
      )}
    </details>
  );
}
