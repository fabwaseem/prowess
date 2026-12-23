// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ArrowLeft01Icon, File01Icon, MinusSignIcon, ShieldCheckIcon, Tick02Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { bySeverity, count, type Mark } from "../api";
import type { Details, Trait } from "../bindings";
import { Code, languageOf } from "./Code";
import { Findings } from "./Findings";
import { Icon } from "./Icon";
import { Markdown } from "./Markdown";

const TABS = ["Instructions", "Files", "Safety", "Details"] as const;
type Tab = (typeof TABS)[number];
const MAIN = "SKILL.md";

const size = (bytes: number) => (bytes < 1024 ? `${bytes} B` : `${Math.ceil(bytes / 1024).toLocaleString()} KB`);

interface Props {
  details: Details;
  /** Must stay the same function between renders. */
  read: (path: string) => Promise<string>;
  /** The instructions, if they are known already. Shown until they are read. */
  early?: string;
  mark?: Mark;
}

/** What is in a skill, installed or not. */
export function SkillBody({ details, read, early, mark }: Props) {
  const [tab, setTab] = useState<Tab>(details.files.length > 0 ? "Instructions" : "Details");
  const [file, setFile] = useState<string>();
  const { findings, files } = details;
  const tabs = files.length > 0 ? TABS : TABS.slice(3);
  const tally: Partial<Record<Tab, number>> = { Files: files.length, Safety: findings.filter((finding) => !finding.accepted).length };

  return (
    <div className="body">
      <div className="tabs" role="tablist" aria-label="Parts of the skill">
        {tabs.map((name) => (
          <button
            key={name}
            role="tab"
            aria-selected={tab === name}
            onClick={() => {
              setTab(name);
              setFile(undefined);
            }}
          >
            {name}
            {!!tally[name] && <span data-warn={name === "Safety" || undefined}>{tally[name]}</span>}
          </button>
        ))}
      </div>
      <div role="tabpanel" aria-label={tab}>
        {tab === "Instructions" && <FileText path={MAIN} read={read} early={early} />}
        {tab === "Files" &&
          (file ? (
            <>
              <button className="ghost back" onClick={() => setFile(undefined)}>
                <Icon of={ArrowLeft01Icon} size={16} />
                {file}
              </button>
              <FileText path={file} read={read} />
            </>
          ) : (
            <ul className="files">
              {files.map((entry) => (
                <li key={entry.path}>
                  <button onClick={() => setFile(entry.path)}>
                    <Icon of={File01Icon} size={16} />
                    <span>{entry.path}</span>
                    <small>{size(entry.bytes)}</small>
                  </button>
                </li>
              ))}
            </ul>
          ))}
        {tab === "Safety" && (
          <>
            {findings.length > 0 ? (
              <Findings of={findings.toSorted(bySeverity)} label="Findings" mark={mark} />
            ) : (
              <p className="clear">
                <Icon of={ShieldCheckIcon} />
                No known danger signs in {count(files.length, "file")}. That does not prove it is safe.
              </p>
            )}
            <Quality of={details.quality} />
          </>
        )}
        {tab === "Details" && <Facts details={details} />}
      </div>
    </div>
  );
}

/** Things that anyone can check in the files. */
export function Quality({ of }: { of: Trait[] }) {
  if (of.length === 0) return null;
  return (
    <section className="quality">
      <h3>
        How it is made{" "}
        <span className="soft">
          {of.filter((one) => one.good).length} of {of.length}
        </span>
      </h3>
      <ul>
        {of
          .toSorted((a, b) => Number(a.good) - Number(b.good))
          .map((one) => (
            <li key={one.text} data-good={one.good || undefined}>
              <Icon of={one.good ? Tick02Icon : MinusSignIcon} size={14} />
              {one.text}
            </li>
          ))}
      </ul>
      <p className="soft">This says nothing about danger, or whether it helps you.</p>
    </section>
  );
}

function FileText({ path, read, early }: { path: string } & Pick<Props, "read" | "early">) {
  const [text, setText] = useState(early);
  const [problem, setProblem] = useState<string>();
  const [plain, setPlain] = useState(false);
  useEffect(() => {
    let current = true;
    setText(early);
    setProblem(undefined);
    read(path).then(
      (found) => current && setText(found),
      (error) => current && setProblem(String(error)),
    );
    return () => {
      current = false;
    };
  }, [path, read, early]);

  if (problem) return <p className="hint bad">Cannot be shown: {problem}</p>;
  if (text === undefined) return <p className="soft">Reading…</p>;
  const readable = /\.md$/i.test(path);
  return (
    <>
      {readable && (
        <label className="switch as-written">
          <input type="checkbox" role="switch" checked={plain} onChange={() => setPlain(!plain)} />
          Exactly as written
        </label>
      )}
      {readable && !plain ? (
        <Markdown text={text} />
      ) : (
        <pre className="file" tabIndex={0}>
          <Code text={text} language={languageOf(path)} />
        </pre>
      )}
    </>
  );
}

function Facts({ details }: { details: Details }) {
  const facts = [
    ["Follows", details.follows],
    ["Commit", details.commit],
    ["Licence", details.license],
    ["Requires", details.requires],
    ["Allowed tools", details.allowedTools],
    ["Folder", details.folder],
  ].filter(([, value]) => value);
  if (facts.length === 0) return <p className="soft">Its author says nothing about licence or requirements.</p>;
  return (
    <dl>
      {facts.map(([label, value]) => (
        <div key={label}>
          <dt>{label}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}
