// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ShieldCheckIcon, UndoIcon } from "@hugeicons/core-free-icons";
import type { Mark } from "../api";
import type { FindingView } from "../bindings";
import { Code, languageOf } from "./Code";
import { Icon } from "./Icon";

/** Places are written as `folder/file:line`. What is quoted from instructions is mostly a command. */
function languageIn(place: string) {
  const language = languageOf(place.replace(/:\d+$/, ""));
  return language === "md" ? "bash" : language;
}

/** Text in which `backticks` mark code. */
export function Words({ of }: { of: string }) {
  return of.split("`").map((part, at) => (at % 2 ? <code key={at}>{part}</code> : part));
}

interface Props {
  of: FindingView[];
  label: string;
  /** Only for what is installed. */
  mark?: Mark;
}

const idsOf = (findings: FindingView[]) => findings.flatMap(({ id }) => id ?? []);

/** Danger signs, with those that were marked as safe put away at the end. */
export function Findings({ of, label, mark }: Props) {
  const open = of.filter((finding) => !finding.accepted);
  const accepted = of.filter((finding) => finding.accepted);
  const ids = idsOf(open);
  return (
    <div className="findings-all">
      {mark && ids.length > 1 && (
        <button onClick={() => mark(ids, true)} title="They come back if the files change">
          <Icon of={ShieldCheckIcon} size={15} />
          Mark all {ids.length} as safe
        </button>
      )}
      {open.length > 0 && <List of={open} label={label} mark={mark} />}
      {accepted.length > 0 && (
        <details className="accepted">
          <summary>{accepted.length} marked as safe</summary>
          <List of={accepted} label={`${label}, marked as safe`} mark={mark} />
        </details>
      )}
    </div>
  );
}

function List({ of, label, mark }: Props) {
  return (
    <ul className="findings" aria-label={label}>
      {of.map((finding, index) => (
        <li key={index} data-severity={finding.accepted ? "info" : finding.severity}>
          <div className="finding-head">
            <b>{finding.title}</b>
            <span className="tag">{finding.severity}</span>
          </div>
          {finding.evidence && (
            <code>
              <Code text={finding.evidence} language={languageIn(finding.place)} />
            </code>
          )}
          <p>
            <Words of={finding.advice} />
          </p>
          <div className="finding-foot">
            <small>{finding.place}</small>
            {mark && finding.id && (
              <button
                className="ghost"
                title={finding.accepted ? undefined : "It comes back if the file changes"}
                onClick={() => mark([finding.id!], !finding.accepted)}
              >
                <Icon of={finding.accepted ? UndoIcon : ShieldCheckIcon} size={14} />
                {finding.accepted ? "Warn me again" : "Mark as safe"}
              </button>
            )}
          </div>
        </li>
      ))}
    </ul>
  );
}
