// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useState } from "react";
import { api } from "../api";
import type { DiffLine } from "../bindings";
import { Code, languageOf } from "./Code";

const SIGNS: Record<string, string> = { added: "+", removed: "−" };

export function Lines({ of, label, language }: { of: DiffLine[]; label: string; language?: ReturnType<typeof languageOf> }) {
  return (
    <pre className="diff" tabIndex={0} aria-label={label}>
      {of.map((line, index) => (
        <span key={index} data-kind={line.kind}>
          <i>{line.line}</i>
          <b>{SIGNS[line.kind]}</b>
          {line.kind === "gap" ? "…" : <Code text={line.text || " "} language={language} />}
        </span>
      ))}
    </pre>
  );
}

/** What two files with instructions say that the other does not. */
export function Difference({ one, other }: { one: string; other: string }) {
  const [lines, setLines] = useState<DiffLine[]>();
  const [problem, setProblem] = useState<string>();
  useEffect(() => void api.compareGuides(one, other).then(setLines, (error) => setProblem(String(error))), [one, other]);
  if (problem) return <p className="report-note">Cannot be shown: {problem}</p>;
  if (!lines) return null;
  return (
    <div className="compare guide-compare">
      <p className="soft">
        {lines.length === 0 ? "They say the same." : `− is only in ${one}, + is only in ${other}.`}
      </p>
      {lines.length > 0 && <Lines of={lines} label={`${one} and ${other}`} language={languageOf(one)} />}
    </div>
  );
}

/** One changed file, compared when it is opened. */
export function Compare({ plan, name, path, kind }: { plan: number; name: string; path: string; kind: string }) {
  const [lines, setLines] = useState<DiffLine[]>();
  const [problem, setProblem] = useState<string>();
  const open = () => {
    if (lines || problem) return;
    api.compare(plan, name, path).then(setLines, (error) => setProblem(String(error)));
  };
  return (
    <details className="compare" onToggle={(event) => event.currentTarget.open && open()}>
      <summary>
        <code>{path}</code> <small data-kind={kind}>{kind}</small>
      </summary>
      {problem && <p className="hint bad">Cannot be shown: {problem}</p>}
      {lines && <Lines of={lines} label={`Changes in ${path}`} language={languageOf(path)} />}
    </details>
  );
}
