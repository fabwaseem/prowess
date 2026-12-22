import { Cancel01Icon } from "@hugeicons/core-free-icons";
import { type ReactNode, useEffect, useRef } from "react";
import { Icon } from "./Icon";

interface Props {
  title: string;
  wide?: boolean;
  close: () => void;
  /** Gets a function that closes it the way Escape does. */
  children: (leave: () => void) => ReactNode;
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
  return (
    <dialog ref={dialog} className={wide ? "wide" : undefined} aria-label={title} onClose={close}>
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
