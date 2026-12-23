// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { MinusSignIcon, Tick02Icon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { api, count } from "../api";
import type { TestPlanView, TriedView } from "../bindings";
import { Icon } from "./Icon";

const lines = (text: string) => text.split("\n").filter((line) => line.trim());
/** What was typed, by skill. Kept while the window is open. */
const typed = new Map<string, [should: string, not: string]>();

/** Asks Claude Code whether the skill starts, after it was shown what that takes. */
export function SkillTest({ name, text }: { name: string; text: string }) {
  const [[should, not], setRequests] = useState(typed.get(name) ?? ["", ""]);
  const [plan, setPlan] = useState<TestPlanView>();
  const [tried, setTried] = useState<TriedView[]>();
  const [problem, setProblem] = useState<string>();
  const [running, setRunning] = useState(false);
  const type = (next: [string, string]) => {
    typed.set(name, next);
    setRequests(next);
    setPlan(undefined);
  };
  const attempt = async (work: () => Promise<void>) => {
    setProblem(undefined);
    setRunning(true);
    try {
      await work();
    } catch (error) {
      setProblem(String(error));
    } finally {
      setRunning(false);
    }
  };
  const look = () =>
    attempt(async () => {
      const cases = [
        ...lines(should).map((request) => ({ request, should: true })),
        ...lines(not).map((request) => ({ request, should: false })),
      ];
      setPlan(await api.planSkillTest(name, text, cases));
    });
  const send = (id: number) =>
    attempt(async () => {
      setPlan(undefined);
      setTried(undefined);
      setTried(await api.testSkill(id));
    });
  return (
    <div className="skill-test">
      <p className="soft">Does it start when it should? Write requests as you would to an agent, one on each line.</p>
      <label>
        Should start it
        <textarea rows={3} value={should} disabled={running} onChange={(event) => type([event.target.value, not])} />
      </label>
      <label>
        Should not start it
        <textarea rows={3} value={not} disabled={running} onChange={(event) => type([should, event.target.value])} />
      </label>
      {problem && <p className="hint bad">{problem}</p>}
      {plan ? (
        <div className="hint" role="group" aria-label="What is asked">
          Claude Code is asked {count(plan.questions, "question")}, with {count(plan.choice, "skill")} to choose from. It gets their names
          and descriptions, and no skill is run. This goes online and counts towards your use.
          <button className="primary" onClick={() => send(plan.id)}>
            Ask
          </button>
        </div>
      ) : (
        <button disabled={running || (!should.trim() && !not.trim())} onClick={look}>
          {running && <i className="spinner" />}
          {running ? "Claude Code is answering…" : "Try it with Claude Code"}
        </button>
      )}
      {tried && (
        <section className="quality" aria-label="Results">
          <h3>
            {tried.filter((one) => one.right).length} of {tried.length} as you expect
          </h3>
          <ul>
            {tried.map((one) => (
              <li key={one.request} data-good={one.right || undefined}>
                <Icon of={one.right ? Tick02Icon : MinusSignIcon} size={14} />
                <span>
                  {one.request}{" "}
                  <small className="soft">
                    {one.failed ?? (one.started ? "Started" : "Did not start")}
                    {one.others.length > 0 && `, but ${one.others.join(", ")} did`}
                  </small>
                </span>
              </li>
            ))}
          </ul>
          <p className="soft">A model does not always do the same.</p>
        </section>
      )}
    </div>
  );
}
