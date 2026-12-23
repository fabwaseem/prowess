// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { Alert02Icon, Cancel01Icon } from "@hugeicons/core-free-icons";
import * as m from "motion/react-m";
import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { filesFor, nameOf } from "../lib/agents";
import { type Item, type Kind, type Sign, factsOf } from "../lib/catalogue";
import css from "./AppDemo.module.css";
import { Glyph, Mono } from "./DemoGlyph";
import { HERE } from "./DemoPage";
import { Icon } from "./Icon";

interface Props {
  item: Item;
  kind: Kind;
  /** Who gets a skill. For a server it is only where the question starts. */
  start: string[];
  close: () => void;
  apply: () => void;
}

/** The dialogs of the app before something is installed: every change, before it is made. */
export function DemoPlan(props: Props) {
  const { item, kind, start } = props;
  const [agents, setAgents] = useState(start);
  const [asking, setAsking] = useState(kind === "servers");
  if (kind === "skills") return <SkillPlan {...props} />;
  if (kind === "plugins") return <PluginPlan {...props} />;
  const common = { ...props, title: `Add ${item.id}` };
  if (asking) {
    return (
      <Dialog key="ask" {...common} note="You see every change before it is made." confirm="Continue" tour="continue" off={agents.length === 0} apply={() => setAsking(false)}>
        <div className={css.offer}>
          <Glyph item={item} size={44} />
          <div>
            <p>{item.about}</p>
            <p className={css.soft}>{item.by}/{item.id} {item.version}</p>
          </div>
        </div>
        <Command text={item.runs ?? ""} />
        <h3>For these agents</h3>
        <div className={css.forAgents}>
          {HERE.map((id) => (
            <label key={id} className={css.pick}>
              <input type="checkbox" checked={agents.includes(id)} onChange={() => setAgents(HERE.filter((one) => (one === id ? !agents.includes(id) : agents.includes(one))))} />
              <Mono id={id} size={15} />{nameOf(id)}
            </label>
          ))}
        </div>
      </Dialog>
    );
  }
  const local = !item.runs?.startsWith("https:");
  return (
    <Dialog key="plan" {...common} again note="Everything else in these files stays as it is." confirm="Add">
      <h3>{local ? "The agents will run this program" : "The agents will connect to"}</h3>
      <Command text={item.runs ?? ""} />
      <p className={css.soft}>No known danger signs. That does not prove it is safe: {local ? "the program can do whatever you can do on this computer." : "it gets what the agent sends to it."}</p>
      {item.key && (
        <div className={css.notice}>
          <Icon icon={Alert02Icon} />
          <div><b>Before you use it</b><p>Set {item.key} before you start the agent.</p></div>
        </div>
      )}
      <h3>Files that change</h3>
      <ul className={css.steps}>
        {agents.map((id) => (
          <li key={id}><b><Mono id={id} />{nameOf(id)}</b><code>{filesFor("server", item.name, [id])[0]}</code></li>
        ))}
      </ul>
    </Dialog>
  );
}

function SkillPlan({ item, start, ...rest }: Props) {
  const { signs } = factsOf("skills", item.name);
  return (
    <Dialog {...rest} title="Review the changes" note="Nothing changes until you confirm." confirm="Install 1 skill">
      <div className={css.planItem}>
        <Glyph item={item} />
        <div>
          <h3>Install {item.name}<span className={css.version}>{item.version}</span></h3>
          <p className={css.soft}>From {item.by}</p>
          <ul className={css.agentTags} aria-label="For">
            {start.map((id) => <li key={id}><Mono id={id} size={15} />{nameOf(id)}</li>)}
          </ul>
          {filesFor("skill", item.name, start).map((folder) => <code key={folder}>{folder}</code>)}
          {signs.length > 0 ? <Signs of={signs} /> : <p className={css.soft}>No known danger signs. That does not prove it is safe.</p>}
        </div>
      </div>
    </Dialog>
  );
}

const PARTS: Record<string, string> = { skills: "Skills", commands: "Commands", agents: "Subagents", hooks: "Runs by itself", servers: "MCP servers" };

function PluginPlan({ item, ...rest }: Props) {
  const { version, parts = {}, signs } = factsOf("plugins", item.name);
  return (
    <Dialog {...rest} title={`Install ${item.name}`} note="Claude Code does this itself, so it is not under History." confirm="Install">
      <p className={css.soft}>For Claude Code, from {item.source} at <code>{version}</code></p>
      {Object.keys(PARTS).map((key) => {
        const all = parts[key];
        if (!all) return null;
        return (
          <section key={key}>
            <h3>{PARTS[key]}{typeof all[0] === "string" && <small> {all.length}</small>}</h3>
            {typeof all[0] === "string" ? (
              <ul className={css.names}>{(all as string[]).map((name) => <li key={name}>{name}</li>)}</ul>
            ) : (
              <dl className={css.runs}>{(all as [string, string][]).map(([name, text], at) => <div key={at}><dt>{name}</dt><dd><code>{text}</code></dd></div>)}</dl>
            )}
          </section>
        );
      })}
      <section>
        <h3>Safety</h3>
        <Signs of={signs} />
      </section>
    </Dialog>
  );
}

const Command = ({ text }: { text: string }) => <code className={css.command}>{text}</code>;

function Signs({ of }: { of: Sign[] }) {
  return (
    <ul className={css.signs}>
      {of.map(({ severity, title, evidence, advice, place }) => (
        <li key={title + place} data-severity={severity}>
          <p><b>{title}</b><span>{severity}</span></p>
          {evidence && <code>{evidence}</code>}
          <p>{advice}</p>
          {place && <small>{place}</small>}
        </li>
      ))}
    </ul>
  );
}

interface DialogProps {
  title: string;
  note: string;
  confirm: string;
  tour?: string;
  off?: boolean;
  /** Follows another one, so it does not come in again. */
  again?: boolean;
  close: () => void;
  apply: () => void;
  children: ReactNode;
}

function Dialog({ title, note, confirm, tour = "confirm", off, again, close, apply, children }: DialogProps) {
  const box = useRef<HTMLDivElement>(null);
  const heading = useRef<HTMLParagraphElement>(null);
  // Only for people in the demo: its tour must not take the focus from elsewhere on the page.
  useLayoutEffect(() => {
    const before = document.activeElement;
    if (again ? before === document.body : box.current?.parentElement?.contains(before)) heading.current?.focus({ preventScroll: true });
    return () => {
      if (before instanceof HTMLElement && before !== document.body) requestAnimationFrame(() => before.isConnected && document.activeElement === document.body && before.focus({ preventScroll: true }));
    };
  }, [again]);
  useEffect(() => {
    const leave = (event: KeyboardEvent) => event.key === "Escape" && box.current?.contains(document.activeElement) && close();
    document.addEventListener("keydown", leave);
    return () => document.removeEventListener("keydown", leave);
  }, [close]);
  return (
    <div ref={box} className={css.scrim} onClick={(event) => event.target === event.currentTarget && close()}>
      <m.div className={css.dialog} role="dialog" aria-label={title} initial={again ? false : { opacity: 0, scale: 0.98 }} animate={{ opacity: 1, scale: 1 }} transition={{ duration: 0.13 }}>
        <div className={css.dialogHead}>
          <p ref={heading} tabIndex={-1}>{title}</p>
          <button type="button" aria-label="Close" onClick={close}><Icon icon={Cancel01Icon} /></button>
        </div>
        <div className={css.plan}>{children}</div>
        <div className={css.dialogFoot}>
          <span>{note}</span>
          <button type="button" onClick={close}>Cancel</button>
          <button type="button" className={css.primary} data-tour={tour} disabled={off} onClick={apply}>{confirm}</button>
        </div>
      </m.div>
    </div>
  );
}
