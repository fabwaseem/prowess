// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ArrowDown01Icon } from "@hugeicons/core-free-icons";
import { type MouseEvent, type ReactNode, useCallback, useRef, useState } from "react";
import { Icon } from "./Icon";
import { Menu, type MenuItem } from "./Menu";

interface Props {
  label: string;
  /** What is chosen now. */
  chosen: string;
  icon: ReactNode;
  items: MenuItem[];
  hue?: string;
  /** Something other than everything is chosen. */
  on?: boolean;
}

/** A button that says what is chosen, with a list to choose from. */
export function DropDown({ label, chosen, icon, items, hue, on }: Props) {
  const [at, setAt] = useState<{ x: number; y: number }>();
  const close = useCallback(() => setAt(undefined), []);
  // Pressing the button closes the list, and the click that follows must not
  // open it again.
  const wasOpen = useRef(false);
  const open = (event: MouseEvent<HTMLButtonElement>) => {
    const { left, bottom } = event.currentTarget.getBoundingClientRect();
    if (!wasOpen.current) setAt({ x: left, y: bottom + 5 });
    wasOpen.current = false;
  };
  return (
    <>
      <button
        className="topic"
        data-hue={hue}
        data-on={on || undefined}
        aria-haspopup="menu"
        aria-expanded={!!at}
        aria-label={`${label}: ${chosen}`}
        onPointerDown={() => (wasOpen.current = !!at)}
        onClick={open}
      >
        {icon}
        {chosen}
        <Icon of={ArrowDown01Icon} size={14} />
      </button>
      {at && <Menu label={label} {...at} items={items} close={close} />}
    </>
  );
}
