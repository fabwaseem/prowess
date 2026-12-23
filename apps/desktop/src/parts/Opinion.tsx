// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { AiChat02Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, count } from "../api";
import type { ModelView, OpinionView, QuestionView, TopicKind, VerdictView } from "../bindings";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";

interface Props {
  kind: TopicKind;
  name: string;
  /** Whose, for servers and plugins. */
  agent?: string;
}

const VERDICTS: Record<VerdictView, string> = {
  nothing: "It sees nothing suspicious",
  unsure: "It is not sure",
  suspicious: "It finds this suspicious",
};

/** Asks a model, after it was shown what would be sent. Never by itself. */
export function Opinion({ kind, name, agent }: Props) {
  const [asking, setAsking] = useState(false);
  const [running, setRunning] = useState<string>();
  const [said, setSaid] = useState<{ by: string; opinion: OpinionView }>();
  const [problem, setProblem] = useState<string>();
  const send = async (id: number, model: ModelView) => {
    setRunning(model.name);
    setProblem(undefined);
    setSaid(undefined);
    try {
      setSaid({ by: model.name, opinion: await api.opinion(id) });
    } catch (error) {
      setProblem(String(error));
    } finally {
      setRunning(undefined);
    }
  };
  return (
    <>
      <div className="trial opinion" aria-live="polite">
        <button disabled={!!running} onClick={() => setAsking(true)}>
          {running ? <i className="spinner" /> : <Icon of={AiChat02Icon} size={15} />}
          {running ? `${running} is reading…` : "Ask a model"}
        </button>
        {problem && <p className="hint bad">{problem}</p>}
        {said && (
          <div className={said.opinion.verdict === "nothing" ? "hint" : "hint warn"}>
            <b>{VERDICTS[said.opinion.verdict]}.</b> {said.opinion.summary}
            {said.opinion.points.length > 0 && (
              <ul className="plain">
                {said.opinion.points.map(([file, text], at) => (
                  <li key={at}>
                    {file && <code>{file}</code>} {text}
                  </li>
                ))}
              </ul>
            )}
            <small className="soft">The opinion of {said.by}. It can be wrong, and what it reads can be written to fool it.</small>
          </div>
        )}
      </div>
      {asking && <Ask {...{ kind, name, agent }} send={send} close={() => setAsking(false)} />}
    </>
  );
}

function Ask({ kind, name, agent, send, close }: Props & { send: (id: number, model: ModelView) => void; close: () => void }) {
  const [models, setModels] = useState<ModelView[]>();
  const [model, setModel] = useState<ModelView>();
  const [question, setQuestion] = useState<QuestionView>();
  const [problem, setProblem] = useState<string>();
  useEffect(() => {
    void api.models().then(
      (found) => {
        setModels(found);
        setModel(found[0]);
      },
      (error) => setProblem(String(error)),
    );
  }, []);
  useEffect(() => {
    if (!model) return;
    let current = true;
    setQuestion(undefined);
    setProblem(undefined);
    api.question(kind, name, agent ?? null, model.id).then(
      (found) => current && setQuestion(found),
      (error) => current && setProblem(String(error)),
    );
    return () => {
      current = false;
    };
  }, [model, kind, name, agent]);
  return (
    <Dialog title={`Ask a model about ${name}`} close={close}>
      {(leave) => (
        <>
          <div className="plan">
            {models?.length === 0 && <p>Nobody can be asked here. Install Claude Code, or start Ollama with a model.</p>}
            {models && models.length > 0 && (
              <fieldset className="models" aria-label="Who is asked">
                {models.map((one) => (
                  <label key={one.id}>
                    <input type="radio" name="model" checked={one.id === model?.id} onChange={() => setModel(one)} />
                    <span>
                      <b>{one.name}</b>
                      <small className="soft">
                        {one.local
                          ? "Runs on this computer. Nothing leaves it."
                          : "Online. The text goes to the company behind it, and counts towards your use."}
                      </small>
                    </span>
                  </label>
                ))}
              </fieldset>
            )}
            {problem && <p className="hint bad">{problem}</p>}
            {question && (
              <details>
                <summary>
                  It would read {count(question.files.length, "text")}, {Math.ceil(question.size / 1000)} KB
                  {question.leftOut.length > 0 && `, and not ${question.leftOut.length} more`}
                </summary>
                <ul className="plain">
                  {question.files.map((file) => (
                    <li key={file}>
                      <code>{file}</code>
                    </li>
                  ))}
                  {question.leftOut.map((file) => (
                    <li key={file} className="soft">
                      <code>{file}</code> no text, or too much of it
                    </li>
                  ))}
                </ul>
              </details>
            )}
          </div>
          <footer>
            <button onClick={leave}>Cancel</button>
            <button
              className="primary"
              disabled={!question || !model}
              onClick={() => {
                leave();
                send(question!.id, model!);
              }}
            >
              Ask
            </button>
          </footer>
        </>
      )}
    </Dialog>
  );
}
