// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useState } from "react";
import { api } from "../api";
import type { DiffLine } from "../bindings";
import { Code, languageOf } from "./Code";

const SIGNS: Record<string, string> = { added: "+", removed: "−" };

/** One changed file, compared when it is opened. */
export function Compare({ plan, name, path, kind }: { plan: number; name: string; path: string; kind: string }) {
  const [lines, setLines] = useState<DiffLine[]>();
  const [problem, setProblem] = useState<string>();
  const language = languageOf(path);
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
      {lines && (
        <pre className="diff" tabIndex={0} aria-label={`Changes in ${path}`}>
          {lines.map((line, index) => (
            <span key={index} data-kind={line.kind}>
              <i>{line.line}</i>
              <b>{SIGNS[line.kind]}</b>
              {line.kind === "gap" ? "…" : <Code text={line.text || " "} language={language} />}
            </span>
          ))}
        </pre>
      )}
    </details>
  );
}
