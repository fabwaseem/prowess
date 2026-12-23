// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { IconSvgElement } from "@hugeicons/react";
import { type KeyboardEvent, useEffect, useLayoutEffect, useRef } from "react";
import { AgentIcon, Icon } from "./Icon";

export interface MenuItem {
  icon: IconSvgElement;
  /** Its logo instead of an icon. */
  agent?: string;
  label: string;
  danger?: boolean;
  off?: boolean;
  /** Starts a new group. */
  apart?: boolean;
  keys?: string;
  /** Said after the label, such as a number. */
  note?: string;
  /** For a list of which one is chosen. */
  chosen?: boolean;
  hue?: string;
  act: () => void;
}

interface Props {
  label: string;
  x: number;
  y: number;
  /** Opens upwards from `y`. */
  above?: boolean;
  items: MenuItem[];
  close: () => void;
}

const EDGE = 8;

/** The menu that a right click or a button opens. */
export function Menu({ label, x, y, above, items, close }: Props) {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = box.current;
    if (!element) return;
    const { width, height } = element.getBoundingClientRect();
    element.style.left = `${Math.max(EDGE, Math.min(x, window.innerWidth - width - EDGE))}px`;
    element.style.top = `${Math.max(EDGE, Math.min(above ? y - height : y, window.innerHeight - height - EDGE))}px`;
  }, [x, y, above]);
  useEffect(() => {
    const before = document.activeElement;
    const first = box.current?.querySelector<HTMLElement>("[aria-checked=true]:not(:disabled)");
    (first ?? box.current?.querySelector<HTMLElement>("button:not(:disabled)"))?.focus();
    const leave = (event: Event) => {
      if (!(event.target instanceof Node && box.current?.contains(event.target))) close();
    };
    document.addEventListener("pointerdown", leave);
    // It would stay behind while the page moves away under it.
    document.addEventListener("wheel", leave, { passive: true });
    window.addEventListener("resize", close);
    window.addEventListener("blur", close);
    return () => {
      document.removeEventListener("pointerdown", leave);
      document.removeEventListener("wheel", leave);
      window.removeEventListener("resize", close);
      window.removeEventListener("blur", close);
      if (before instanceof HTMLElement) before.focus({ preventScroll: true });
    };
  }, [close]);

  const press = (event: KeyboardEvent) => {
    event.stopPropagation();
    if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      close();
      return;
    }
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!by) return;
    event.preventDefault();
    const buttons = [...(box.current?.querySelectorAll<HTMLElement>("button:not(:disabled)") ?? [])];
    const at = buttons.indexOf(document.activeElement as HTMLElement);
    buttons[(at + by + buttons.length) % buttons.length]?.focus();
  };
  return (
    <div className="menu" role="menu" aria-label={label} ref={box} style={{ left: x, top: y }} onKeyDown={press}>
      {items.map((item) => (
        <button
          key={item.label}
          role={item.chosen === undefined ? "menuitem" : "menuitemradio"}
          aria-checked={item.chosen}
          data-hue={item.hue}
          className={item.danger ? "danger" : undefined}
          data-apart={item.apart || undefined}
          disabled={item.off}
          onMouseMove={(event) => event.currentTarget.focus()}
          onClick={() => {
            close();
            item.act();
          }}
        >
          {item.agent ? <AgentIcon id={item.agent} size={16} /> : <Icon of={item.icon} size={16} />}
          <span>{item.label}</span>
          {item.note && <small>{item.note}</small>}
          {item.keys && <kbd>{item.keys}</kbd>}
        </button>
      ))}
    </div>
  );
}
