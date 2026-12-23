// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Add01Icon, Alert02Icon, FileAddIcon, GitCompareIcon, Share08Icon, UndoIcon } from "@hugeicons/core-free-icons";
import { useCallback, useEffect, useState } from "react";
import { api, count, type Run } from "../api";
import type { GuideFile, GuidePlan, Guides, GuideText, Overview } from "../bindings";
import { Dialog } from "../parts/Dialog";
import { Difference } from "../parts/Compare";
import { DropDown } from "../parts/DropDown";
import { Empty } from "../parts/Empty";
import { GuideShare } from "../parts/GuideShare";
import { AgentIcon, Icon } from "../parts/Icon";

interface Props {
  overview: Overview;
  /** Counts how often everything was read. */
  reads: number;
  busy: boolean;
  run: Run;
}

/** Text that was typed and not saved, by project and file. Kept while the window is open. */
const drafts = new Map<string, string>();

const when = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
const START = "# Instructions\n\n";

/** The files that agents read before they start, such as AGENTS.md. */
export function Instructions({ overview, reads, busy, run }: Props) {
  const [found, setFound] = useState<Guides>();
  const [wanted, setWanted] = useState<string>();
  const [open, setOpen] = useState<GuideText>();
  const [text, setText] = useState("");
  const [together, setTogether] = useState(true);
  const [plan, setPlan] = useState<GuidePlan>();
  const [other, setOther] = useState<string>();
  const [earlier, setEarlier] = useState(false);
  const keyFor = useCallback((name: string) => `${overview.project} ${name}`, [overview.project]);

  const read = useCallback(async () => setFound(await api.guides()), []);
  useEffect(() => void run("Reading the instructions", read), [reads, run, read]);
  const name = wanted ?? found?.files[0]?.name;
  const load = useCallback(
    async (file: string) => {
      const next = await api.guideText(file);
      setOpen(next);
      setText(drafts.get(keyFor(file)) ?? (next.seen === null ? START : next.text));
    },
    [keyFor],
  );
  useEffect(() => {
    if (name) void run("Opening the file", () => load(name));
  }, [name, found, run, load]);

  const nameOf = (id: string) => overview.agents.find((agent) => agent.id === id)?.name ?? id;
  const names = (ids: string[]) => ids.map(nameOf).join(", ");
  const files = found?.files ?? [];
  const file = files.find((one) => one.name === open?.name);
  const alike = file?.same ? files.filter((one) => one.name !== file.name && one.same === file.same) : [];
  const isNew = open?.seen === null;
  const dirty = !!open && (isNew || text !== open.text);

  const type = (next: string) => {
    setText(next);
    if (!open) return;
    if (next === open.text) drafts.delete(keyFor(open.name));
    else drafts.set(keyFor(open.name), next);
  };
  const forget = () => {
    if (!open) return;
    drafts.delete(keyFor(open.name));
    if (isNew) {
      setOpen(undefined);
      setWanted(undefined);
    } else setText(open.text);
  };
  const save = () =>
    void run("Saving", async () => {
      if (!open) return;
      await api.saveGuide(open.name, text, open.seen, together ? alike.map((one) => one.name) : []);
      drafts.delete(keyFor(open.name));
      await Promise.all([read(), load(open.name)]);
      return "Saved. Agents read it when they start again.";
    });
  const share = () => open && void run("Looking at what the agents have", async () => setPlan(await api.planGuide(open.name)));

  // Every place for instructions that has no file yet, those of the most agents first.
  const mains = Map.groupBy(
    (found?.agents ?? []).filter((one) => one.main && !files.some((file) => file.name === one.main)),
    (one) => one.main!,
  );
  const places = [...mains].sort(([, a], [, b]) => b.length - a.length);
  const create = places.length > 0 && (
    <DropDown
      label="New file"
      chosen="New file"
      icon={<Icon of={Add01Icon} size={16} />}
      items={places.map(([main, agents]) => ({
        icon: FileAddIcon,
        label: main,
        note: names(agents.map((one) => one.agent)),
        act: () => setWanted(main),
      }))}
    />
  );
  const lines = (list: GuideFile[]) =>
    list.map((one) => (
      <li key={one.name}>
        <button className="guide-row" aria-current={one.name === open?.name || undefined} title={one.path} onClick={() => setWanted(one.name)}>
          <b>
            {one.name}
            {drafts.has(keyFor(one.name)) && <i role="img" aria-label="Not saved" />}
          </b>
          <span className="guide-readers">
            {one.readers.map((id) => (
              <AgentIcon key={id} id={id} size={14} />
            ))}
            <small>{one.readers.length > 0 ? names(one.readers) : "None of your agents reads it"}</small>
          </span>
        </button>
      </li>
    ));
  const rules = files.filter((one) => one.rule);
  const without = (found?.agents ?? []).filter((one) => one.reads.length === 0 && one.main);

  return (
    <div className="page">
      <div className="page-head">
        <div>
          <h1>Instructions</h1>
          <p className="soft">What your agents read before they start, {overview.project ? "in this project" : "for all your projects"}</p>
        </div>
        <div className="guide-tools">
          {found && found.changes.length > 0 && (
            <button onClick={() => setEarlier(true)}>
              <Icon of={UndoIcon} size={16} />
              Earlier versions
            </button>
          )}
          {create}
        </div>
      </div>
      {found && files.length === 0 && !open && (
        <Empty title="No instructions yet">
          <p>
            Write down once how you want your agents to work, such as which commands run your tests. They read it at the start of
            every conversation.
          </p>
          {places[0] && (
            <button className="primary" disabled={busy} onClick={() => setWanted(places[0]![0])}>
              <Icon of={FileAddIcon} />
              Start {places[0][0]}
            </button>
          )}
        </Empty>
      )}
      {open && (
        <div className="guides">
          <nav aria-label="Files">
            <ul>
              {isNew && (
                <li>
                  <button className="guide-row" aria-current>
                    <b>
                      {open.name}
                      <i role="img" aria-label="Not saved" />
                    </b>
                    <small>New</small>
                  </button>
                </li>
              )}
              {lines(files.filter((one) => !one.rule))}
            </ul>
            {rules.length > 0 && (
              <>
                <h2>Rules</h2>
                <ul>{lines(rules)}</ul>
              </>
            )}
            {without.length > 0 && files.length > 0 && (
              <>
                <h2>Find nothing here</h2>
                <ul className="guide-without">
                  {without.map((one) => (
                    <li key={one.agent}>
                      <AgentIcon id={one.agent} size={15} />
                      {nameOf(one.agent)}
                    </li>
                  ))}
                </ul>
              </>
            )}
          </nav>
          <section aria-label={open.name}>
            <div className="guide-head">
              <h2>{open.name}</h2>
              {!isNew && files.length > 1 && (
                <DropDown
                  label="Compare with"
                  chosen="Compare"
                  icon={<Icon of={GitCompareIcon} size={16} />}
                  items={files.filter((one) => one.name !== open.name).map((one) => ({ icon: GitCompareIcon, label: one.name, act: () => setOther(one.name) }))}
                />
              )}
              {!isNew && !file?.rule && (
                <button disabled={busy || dirty} title={dirty ? "Save it first" : undefined} onClick={share}>
                  <Icon of={Share08Icon} size={16} />
                  Share with all agents
                </button>
              )}
            </div>
            {!!file?.passedOver.length && (
              <p className="soft">
                {names(file.passedOver)} {file.passedOver.length > 1 ? "do" : "does"} not read this, because another file comes first there.
              </p>
            )}
            {!!file?.tooLongFor.length && (
              <p className="hint bad">
                <Icon of={Alert02Icon} size={15} /> Too long for {names(file.tooLongFor)}, which {file.tooLongFor.length > 1 ? "leave" : "leaves"} out a part or all of it.
              </p>
            )}
            <textarea className="mono" aria-label={`Text of ${open.name}`} spellCheck={false} value={text} disabled={busy && !dirty} onChange={(event) => type(event.target.value)} />
            <footer>
              {alike.length > 0 && dirty ? (
                <label>
                  <input type="checkbox" checked={together} onChange={() => setTogether(!together)} />
                  Also change {alike.map((one) => one.name).join(", ")}, which {alike.length > 1 ? "say" : "says"} the same
                </label>
              ) : (
                <span className="soft">{count(text.length, "letter")}, read at every start</span>
              )}
              {dirty && <button onClick={forget}>Discard</button>}
              <button className="primary" disabled={busy || !dirty} onClick={save}>
                Save
              </button>
            </footer>
          </section>
        </div>
      )}
      {plan && (
        <GuideShare
          plan={plan}
          nameOf={nameOf}
          apply={() => {
            setPlan(undefined);
            void run("Writing the files", async () => {
              await api.shareGuide(plan.id);
              await read();
              return "Done. Agents read it when they start again.";
            });
          }}
          close={() => setPlan(undefined)}
        />
      )}
      {other && open && (
        <Dialog wide title={`${open.name} and ${other}`} close={() => setOther(undefined)}>
          {() => <Difference one={open.name} other={other} />}
        </Dialog>
      )}
      {earlier && found && (
        <Dialog title="Earlier versions" close={() => setEarlier(false)}>
          {(leave) => (
            <>
              <p className="report-note">Each line is a change that was made here. Undoing one puts back the text from before it, and can be undone as well.</p>
              <ul className="guide-changes">
                {found.changes.map((change) => (
                  <li key={change.id}>
                    <div>
                      <b>{change.files.join(", ")}</b>
                      <small>{when.format(change.time * 1000)}</small>
                    </div>
                    <button
                      disabled={busy}
                      aria-label={`Undo the change to ${change.files.join(", ")}`}
                      onClick={() => {
                        leave();
                        void run("Putting it back", async () => {
                          await api.undoGuide(change.id);
                          await read();
                          return "The text from before is back.";
                        });
                      }}
                    >
                      Undo
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
        </Dialog>
      )}
    </div>
  );
}
