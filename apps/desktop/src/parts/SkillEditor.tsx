// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useState } from "react";
import { api, bySeverity, count } from "../api";
import type { CheckedTextView, OwnTextView } from "../bindings";
import { Dialog } from "./Dialog";
import { Findings } from "./Findings";
import { Markdown } from "./Markdown";
import { Quality } from "./SkillBody";
import { SkillTest } from "./SkillTest";

const TABS = ["Write", "Preview", "Test"] as const;
/** Long enough not to check every letter. */
const PAUSE = 300;
/** Text that was typed and not saved, by the path of its file. Kept while the window is open. */
const drafts = new Map<string, string>();

interface Props {
  name: string;
  /** `copied` means that the agents have a copy, which has to be updated. */
  saved: (copied: boolean) => void;
  close: () => void;
}

/** Writes the instructions of one's own skill, and says at once what is wrong with them. */
export function SkillEditor({ name, saved, close }: Props) {
  const [own, setOwn] = useState<OwnTextView>();
  const [text, setText] = useState("");
  const [checked, setChecked] = useState<CheckedTextView>();
  const [tab, setTab] = useState<(typeof TABS)[number]>("Write");
  const [problem, setProblem] = useState<string>();
  const [saving, setSaving] = useState(false);
  useEffect(() => {
    let current = true;
    api.ownText(name).then(
      (found) => {
        if (!current) return;
        setOwn(found);
        setText(drafts.get(found.path) ?? found.text);
      },
      (error) => current && setProblem(String(error)),
    );
    return () => {
      current = false;
    };
  }, [name]);
  useEffect(() => {
    if (!own) return;
    let current = true;
    const later = setTimeout(
      () =>
        api.checkText(name, text).then(
          (found) => current && setChecked(found),
          (error) => current && setProblem(String(error)),
        ),
      PAUSE,
    );
    return () => {
      current = false;
      clearTimeout(later);
    };
  }, [name, own, text]);

  const type = (next: string) => {
    setText(next);
    setProblem(undefined);
    if (own && next !== own.text) drafts.set(own.path, next);
    else if (own) drafts.delete(own.path);
  };
  const dirty = !!own && text !== own.text;
  return (
    <Dialog wide title={`Write ${name}`} close={close}>
      {(leave) => (
        <>
          <div className="plan editor">
            {own && (
              <div className="tabs" role="tablist" aria-label="What to do with the text">
                {TABS.map((one) => (
                  <button key={one} role="tab" aria-selected={tab === one} onClick={() => setTab(one)}>
                    {one}
                  </button>
                ))}
              </div>
            )}
            {problem && <p className="hint bad">{problem}</p>}
            {own && (
              <div className="editor-parts">
                <div role="tabpanel" aria-label={tab}>
                  {tab === "Write" && (
                    <textarea
                      className="mono"
                      aria-label={`Text of ${name}`}
                      spellCheck={false}
                      value={text}
                      onChange={(event) => type(event.target.value)}
                    />
                  )}
                  {tab === "Preview" && <Markdown text={text} />}
                  {tab === "Test" && <SkillTest name={name} text={text} />}
                </div>
                {checked && <Checked of={checked} />}
              </div>
            )}
          </div>
          <footer>
            <span className="soft path" title={own?.path}>
              {own?.path}
            </span>
            {dirty ? (
              <button onClick={() => type(own.text)}>Discard</button>
            ) : (
              own?.earlier && (
                <button
                  title="Shows what it said before the last change. Nothing is written until you save."
                  onClick={() => type(own.earlier!)}
                >
                  Earlier version
                </button>
              )
            )}
            <button
              className="primary"
              disabled={!dirty || saving}
              onClick={async () => {
                if (!own) return;
                setSaving(true);
                try {
                  const now = await api.saveText(name, text, own.seen);
                  drafts.delete(own.path);
                  leave();
                  saved(now.copied);
                } catch (error) {
                  setProblem(String(error));
                } finally {
                  setSaving(false);
                }
              }}
            >
              Save
            </button>
          </footer>
        </>
      )}
    </Dialog>
  );
}

function Checked({ of }: { of: CheckedTextView }) {
  return (
    <aside aria-label="Check" aria-live="polite">
      <p>
        <b>About {of.start.toLocaleString()} tokens</b> in every conversation, and {of.whole.toLocaleString()} once it is used
      </p>
      {of.issues.length > 0 && (
        <ul className="plain">
          {of.issues.map(([text, bad]) => (
            <li key={text} className={bad ? "bad" : undefined}>
              {text}
            </li>
          ))}
        </ul>
      )}
      {of.findings.length > 0 && (
        <details>
          <summary>{count(of.findings.length, "danger sign")}</summary>
          <Findings of={of.findings.toSorted(bySeverity)} label="Danger signs" />
        </details>
      )}
      <Quality of={of.quality} />
    </aside>
  );
}
