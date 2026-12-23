// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import {
  Alert02Icon,
  CancelCircleIcon,
  CheckmarkCircle02Icon,
  InformationCircleIcon,
  Delete02Icon,
  Refresh01Icon,
  ShieldBanIcon,
  ShieldCheckIcon,
} from "@hugeicons/core-free-icons";
import { useCallback, useEffect } from "react";
import { api, count, type Run } from "../api";
import type { Health, Rules } from "../bindings";
import { Words } from "../parts/Findings";
import { Icon } from "../parts/Icon";

const LEVELS = {
  error: { icon: CancelCircleIcon, title: "Broken" },
  warning: { icon: Alert02Icon, title: "Worth a look" },
  info: { icon: InformationCircleIcon, title: "Good to know" },
  ok: { icon: CheckmarkCircle02Icon, title: "Fine" },
};
type Level = keyof typeof LEVELS;

export interface Checked {
  checks: Health[];
  rules: Rules;
}

export async function checkHealth(): Promise<Checked> {
  const [checks, rules] = await Promise.all([api.health(), api.rules()]);
  return { checks, rules };
}

interface Props {
  /** From the last check. It is shown until the next one is done. */
  found?: Checked;
  setFound: (found: Checked) => void;
  run: Run;
  busy: boolean;
}

export function HealthPage({ found, setFound, run, busy }: Props) {
  const check = useCallback(
    () =>
      run("Checking", async () => setFound(await checkHealth())),
    [run, setFound],
  );
  useEffect(() => void check(), [check]);

  const remove = (link: string) =>
    void run("Deleting the link", async () => {
      await api.deleteLink(link);
      setFound(await checkHealth());
      return "The link is gone.";
    });

  const at = (level: Level) => found?.checks.filter((one) => one.level === level) ?? [];
  const broken = found?.rules.broken ?? [];
  const problems = at("error").length + at("warning").length + broken.length;
  const worst = at("error").length + broken.length > 0 ? "error" : problems > 0 ? "warning" : "ok";
  return (
    <div className="page">
      <div className="page-head">
        <h1>Health</h1>
        <button disabled={busy} onClick={() => void check()}>
          <Icon of={Refresh01Icon} />
          Check again
        </button>
      </div>
      {!found && <p className="nothing">Checking your skills, servers and agents…</p>}
      {found && (
        <>
          <div className="verdict" data-level={worst}>
            <Icon of={LEVELS[worst].icon} size={34} />
            <div>
              <h2>{problems === 0 ? "Everything is in order" : `${count(problems, "thing")} to look at`}</h2>
              <p>
                {found.rules.active
                  ? broken.length > 0
                    ? "Something installed breaks your policy."
                    : "Every installed skill and MCP server follows your policy."
                  : "No policy is set, so any source and server is allowed."}
              </p>
            </div>
            <Icon of={found.rules.active && broken.length > 0 ? ShieldBanIcon : ShieldCheckIcon} size={34} />
          </div>
          {broken.length > 0 && (
            <section className="checks" data-level="error">
              <h2>Against your policy</h2>
              <ul>
                {broken.map((line) => (
                  <li key={line}>
                    <Icon of={ShieldBanIcon} size={20} />
                    <p>{line}</p>
                  </li>
                ))}
              </ul>
            </section>
          )}
          {(Object.keys(LEVELS) as Level[]).map((level) => {
            const checks = at(level);
            if (checks.length === 0) return null;
            return (
              <section className="checks" key={level} data-level={level}>
                <h2>{LEVELS[level].title}</h2>
                <ul>
                  {checks.map((one, index) => (
                    <li key={index}>
                      <Icon of={LEVELS[level].icon} size={20} />
                      <p>
                        <Words of={one.message} />
                        {one.fix && (
                          <small>
                            <Words of={one.fix} />
                          </small>
                        )}
                      </p>
                      {one.deadLink && (
                        <button disabled={busy} onClick={() => remove(one.deadLink!)}>
                          <Icon of={Delete02Icon} size={15} />
                          Delete the link
                        </button>
                      )}
                    </li>
                  ))}
                </ul>
              </section>
            );
          })}
        </>
      )}
    </div>
  );
}
