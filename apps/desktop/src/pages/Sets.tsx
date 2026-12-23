// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Delete02Icon, Edit02Icon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useState } from "react";
import { api, count, type Run } from "../api";
import type { MadePlugin, MemberView, Overview, PluginRecipe, SetPlanView, Sets as All, SetSwitch, SetupSaved, SetView } from "../bindings";
import { Dialog } from "../parts/Dialog";
import { Empty } from "../parts/Empty";
import { Icon } from "../parts/Icon";
import { PluginMaker } from "../parts/PluginMaker";
import { SetForm } from "../parts/SetForm";
import { Saved, Setup } from "../parts/Setup";
import { KIND_NAMES, Members, SetPlan } from "../parts/SetPlan";

interface Props {
  overview: Overview;
  /** Counts how often everything was read. */
  reads: number;
  busy: boolean;
  run: Run;
  /** Reads everything again. */
  changed: () => Promise<void>;
}

const tally = (members: MemberView[]) =>
  Object.entries(KIND_NAMES)
    .map(([kind, name]) => [members.filter((one) => one.kind === kind).length, name] as const)
    .filter(([many]) => many > 0)
    .map(([many, name]) => count(many, name))
    .join(", ");

/** Skills, servers and plugins that are turned on and off together. */
export function Sets({ overview, reads, busy, run, changed }: Props) {
  const [all, setAll] = useState<All>();
  const [form, setForm] = useState<{ set?: SetView }>();
  const [going, setGoing] = useState<SetView>();
  const [plan, setPlan] = useState<SetPlanView>();
  const [making, setMaking] = useState<SetView>();
  const [shared, setShared] = useState<SetupSaved>();
  const [made, setMade] = useState<MadePlugin>();
  const read = useCallback(async () => setAll(await api.sets()), []);
  useEffect(() => {
    void run("Reading the sets", read);
  }, [reads, run, read]);

  const save = (before: SetView | undefined, name: string, members: MemberView[]) =>
    void run("Saving", async () => {
      await api.saveSet(before?.name ?? null, name, members);
      await read();
    });
  const ask = (set: SetView, how: SetSwitch) =>
    void run("Working out what would change", async () => setPlan(await api.planSet(set.name, how)), true);
  const apply = (allowCritical: boolean) =>
    void run("Making the changes", async () => {
      if (!plan) return;
      setPlan(undefined);
      try {
        await api.applySet(plan.id, allowCritical);
      } finally {
        await changed();
      }
      return "Done. Agents notice it when they start again.";
    });

  const share = (set: SetView) => void run("Writing the file", async () => setShared((await api.shareSet(set.name)) ?? undefined));
  const makePlugin = (recipe: PluginRecipe) =>
    void run("Making the plugin", async () => {
      const done = await api.makePlugin(recipe);
      if (done) setMade(done);
    });

  const make = (
    <button className="primary" disabled={busy} onClick={() => setForm({})}>
      <Icon of={Add01Icon} />
      New set
    </button>
  );
  const sets = all?.sets ?? [];
  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Sets</h1>
          <p className="soft">Things you turn on and off together{overview.project ? ", in this project" : ""}</p>
        </div>
        <div className="head-tools">
          {!overview.project && (
            <Setup run={run} busy={busy} changed={async () => void (await Promise.all([changed(), read()]))}>
              {(_, load) => (
                <button disabled={busy} onClick={load}>
                  Load a shared set
                </button>
              )}
            </Setup>
          )}
          {sets.length > 0 && make}
        </div>
      </div>
      {all && sets.length === 0 && (
        <Empty title="No sets yet">
          <p>
            Put the skills, MCP servers and plugins that you need for one kind of work into a set, such as Writing. Then
            you turn them on together, and the others off. That also keeps the context of your agents small.
          </p>
          {make}
        </Empty>
      )}
      <ul className="sets">
        {sets.map((set) => {
          const nothing = set.members.every((one) => one.on === null);
          return (
            <li key={set.name}>
              <div className="set-head">
                <h2>{set.name}</h2>
                <span className={set.on ? "tag new" : "tag"}>
                  {nothing ? "Not installed" : set.on === null ? "Partly on" : set.on ? "On" : "Off"}
                </span>
                <p className="soft">{tally(set.members)}</p>
                <button className="ghost square" disabled={busy} aria-label={`Change ${set.name}`} onClick={() => setForm({ set })}>
                  <Icon of={Edit02Icon} />
                </button>
                <button className="ghost square" disabled={busy} aria-label={`Delete ${set.name}`} onClick={() => setGoing(set)}>
                  <Icon of={Delete02Icon} />
                </button>
              </div>
              <Members of={set.members} />
              <div className="set-tools">
                <button className="primary" disabled={busy || nothing} aria-label={`Use only this: ${set.name}`} title="Turns this on, and off what only other sets have" onClick={() => ask(set, "only")}>
                  Use only this
                </button>
                <button disabled={busy || nothing || set.on === true} aria-label={`Turn on ${set.name}`} onClick={() => ask(set, "on")}>
                  Turn on
                </button>
                <button disabled={busy || nothing || set.on === false} aria-label={`Turn off ${set.name}`} onClick={() => ask(set, "off")}>
                  Turn off
                </button>
                <button disabled={busy || nothing} aria-label={`Make a plugin from ${set.name}`} onClick={() => setMaking(set)}>
                  Make a plugin
                </button>
                {!overview.project && (
                  <button disabled={busy || nothing} aria-label={`Share ${set.name}`} title="As a file for somebody else, without keys" onClick={() => share(set)}>
                    Share
                  </button>
                )}
              </div>
            </li>
          );
        })}
      </ul>
      {form && all && (
        <SetForm
          set={form.set}
          choices={all.choices}
          agents={overview.agents}
          save={(name, members) => save(form.set, name, members)}
          close={() => setForm(undefined)}
        />
      )}
      {shared && <Saved saved={shared} title="The set is ready to share" close={() => setShared(undefined)} />}
      {making && <PluginMaker set={making} make={makePlugin} close={() => setMaking(undefined)} />}
      {made && (
        <Dialog title="The plugin is made" close={() => setMade(undefined)}>
          {(leave) => (
            <>
              <div className="plan">
                <p>
                  Put its folder into a repository of its own on GitHub. How others install it is in the documentation of their agent; in
                  Claude Code it is <code>/plugin marketplace add owner/repository</code>.
                </p>
                {made.needs.length > 0 && <p>Whoever installs it has to set {made.needs.join(", ")}.</p>}
                <ul className="plain">
                  {made.notes.map((note) => (
                    <li key={note}>{note}</li>
                  ))}
                </ul>
              </div>
              <footer>
                <button className="primary" onClick={leave}>
                  Done
                </button>
              </footer>
            </>
          )}
        </Dialog>
      )}
      {plan && (
        <SetPlan
          plan={plan}
          apply={apply}
          cancel={() => {
            setPlan(undefined);
            void api.discard();
          }}
        />
      )}
      {going && (
        <Dialog title={`Delete the set ${going.name}?`} close={() => setGoing(undefined)}>
          {(leave) => (
            <>
              <p className="report-note">Only the set goes. What is in it stays installed, and on or off as it is now.</p>
              <footer>
                <span />
                <button onClick={leave}>Cancel</button>
                <button
                  className="primary danger"
                  onClick={() => {
                    leave();
                    void run("Deleting the set", async () => {
                      await api.deleteSet(going.name);
                      await read();
                    });
                  }}
                >
                  Delete
                </button>
              </footer>
            </>
          )}
        </Dialog>
      )}
    </div>
  );
}
