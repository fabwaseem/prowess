// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Cancel01Icon } from "@hugeicons/core-free-icons";
import { type MouseEvent, type ReactNode, type RefObject, useEffect, useRef } from "react";
import { Icon } from "./Icon";

interface Props {
  title: string;
  wide?: boolean;
  close: () => void;
  /** Gets a function that closes it the way Escape does. */
  children: (leave: () => void) => ReactNode;
}

/**
 * Leaves when someone presses and releases outside. Both, or selecting text
 * and letting go too far out would throw away what is in the dialog.
 */
export function useOutside(dialog: RefObject<HTMLDialogElement | null>, leave: () => void) {
  const pressed = useRef(false);
  const outside = (event: MouseEvent) => {
    if (event.target !== dialog.current) return false;
    const box = dialog.current!.getBoundingClientRect();
    return event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom;
  };
  return {
    onMouseDown: (event: MouseEvent) => {
      pressed.current = outside(event);
    },
    onClick: (event: MouseEvent) => {
      if (pressed.current && outside(event)) leave();
      pressed.current = false;
    },
  };
}

export function Dialog({ title, wide, close, children }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    dialog.current?.showModal();
    // Starting here reads the title first, and Enter confirms nothing.
    heading.current?.focus();
  }, []);
  const leave = () => dialog.current?.close();
  const outside = useOutside(dialog, leave);
  return (
    <dialog ref={dialog} className={wide ? "wide" : undefined} aria-label={title} onClose={close} {...outside}>
      <div className="dialog-head">
        <h2 ref={heading} tabIndex={-1}>
          {title}
        </h2>
        <button className="ghost square" aria-label="Close" onClick={leave}>
          <Icon of={Cancel01Icon} />
        </button>
      </div>
      {children(leave)}
    </dialog>
  );
}
