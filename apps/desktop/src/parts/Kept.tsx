// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ArrowDown01Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { type FormEvent, useEffect, useState } from "react";
import { api, count } from "../api";
import type { KeptView, Overview, TraceView } from "../bindings";
import { Findings } from "./Findings";
import { AgentIcon, Icon } from "./Icon";
import { Markdown } from "./Markdown";

const FIRST = 20;
const day = (seconds: number | null) => (seconds ? new Date(seconds * 1000).toLocaleDateString() : "");

/** Memories and tasks of agents, and a search for what is left of something. */
export function Kept({ overview }: { overview: Overview }) {
  const [kept, setKept] = useState<KeptView[]>();
  const [problem, setProblem] = useState<string>();
  const [most, setMost] = useState(FIRST);
  useEffect(() => void api.kept().then(setKept, (error) => setProblem(String(error))), [overview]);
  if (problem) return <p className="hint bad">What agents remember could not be read. {problem}</p>;
  if (!kept) return null;
  const sorted = [...kept].sort((a, b) => Number(b.findings.length > 0) - Number(a.findings.length > 0));
  return (
    <>
      {kept.length > 0 && (
        <section className="agent-hooks" aria-label="What agents remember">
          <h2>What agents remember</h2>
          <p className="soft">
            {count(kept.length, "file")} that agents wrote for themselves, the newest first. They read them again later, so something wrong
            in one stays. To make an agent forget one, delete the file.
          </p>
          <ul className="risks">
            {sorted.slice(0, most).map((one) => (
              <Remembered key={one.path} of={one} />
            ))}
          </ul>
          {sorted.length > most && (
            <button className="more" onClick={() => setMost(most + 100)}>
              Show more
            </button>
          )}
        </section>
      )}
      <Traces />
    </>
  );
}

function Remembered({ of }: { of: KeptView }) {
  const [text, setText] = useState<string>();
  const [problem, setProblem] = useState<string>();
  const read = () => {
    if (text === undefined) void api.keptText(of.path).then(setText, (error) => setProblem(String(error)));
  };
  return (
    <li>
      <details onToggle={(event) => event.currentTarget.open && read()}>
        <summary>
          <AgentIcon id={of.agent} size={18} />
          <span className="kept-name">
            {of.name}
            {of.of && <small className="soft"> {of.of}</small>}
          </span>
          {of.isTask ? <span className="tag">Task</span> : <span />}
          <span className="soft">{of.findings.length > 0 ? count(of.findings.length, "finding") : day(of.changed)}</span>
          <Icon of={ArrowDown01Icon} />
        </summary>
        <p className="soft">{of.path}</p>
        {of.findings.length > 0 && <Findings of={of.findings} label={`Findings in ${of.name}`} />}
        {problem && <p className="hint bad">Cannot be shown: {problem}</p>}
        {text !== undefined && (
          <div className="served-text">
            <Markdown text={text} />
          </div>
        )}
      </details>
    </li>
  );
}

/** For what may stay behind after something was removed. */
function Traces() {
  const [names, setNames] = useState("");
  const [found, setFound] = useState<{ names: string; traces: TraceView[] }>();
  const [problem, setProblem] = useState<string>();
  const [busy, setBusy] = useState(false);
  const look = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setProblem(undefined);
    try {
      setFound({ names: names.trim(), traces: await api.traces(names) });
    } catch (error) {
      setProblem(String(error));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="agent-hooks" aria-label="What is left behind">
      <h2>What is left behind</h2>
      <p className="soft">
        After you removed something suspicious, look for its name or website in memories, tasks, hooks, instructions, and what starts with
        your computer or terminal.
      </p>
      <form className="search" role="search" onSubmit={look}>
        <Icon of={Search01Icon} />
        <input
          aria-label="Name or website"
          placeholder="Name or website of what you removed"
          value={names}
          onChange={(event) => setNames(event.target.value)}
        />
        <button disabled={busy || !names.trim()}>Look for it</button>
      </form>
      {problem && <p className="hint bad">{problem}</p>}
      {found && (
        <div aria-live="polite">
          {found.traces.every((trace) => trace.lines.length === 0 && trace.findings.length > 0) && (
            <p className="soft">
              Nothing speaks of {found.names}. Scheduled tasks of the system and what is in databases were not looked at.
            </p>
          )}
          <ul className="traces">
            {found.traces.map((trace) => (
              <li key={trace.what + trace.place}>
                <b>{trace.what}</b> <small className="soft">{trace.place}</small>
                {trace.lines.map((line, at) => (
                  <p key={at}>
                    <code>{line.text}</code>
                  </p>
                ))}
                {trace.more > 0 && <small className="soft">and {count(trace.more, "more line")}</small>}
                {trace.findings.length > 0 && <Findings of={trace.findings} label={`Findings in ${trace.place}`} />}
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
