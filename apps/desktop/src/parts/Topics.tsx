import { ArrowDown01Icon, GridViewIcon } from "@hugeicons/core-free-icons";
import { type MouseEvent, useCallback, useRef, useState } from "react";
import { GROUPS } from "../topics";
import { Icon } from "./Icon";
import { Menu, type MenuItem } from "./Menu";

interface Props {
  /** How many each topic has now. */
  sizes: ReadonlyMap<string, number>;
  total: number;
  chosen?: string;
  choose: (group?: string) => void;
}

/** What the skills are about, as a list that drops down. */
export function Topics({ sizes, total, chosen, choose }: Props) {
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
  const items: MenuItem[] = [
    { icon: GridViewIcon, label: "All topics", note: total.toLocaleString(), chosen: !chosen, act: () => choose() },
    ...Object.entries(GROUPS).map(([label, { icon, hue }], index) => {
      const size = sizes.get(label) ?? 0;
      return {
        icon,
        hue,
        label,
        note: size.toLocaleString(),
        chosen: chosen === label,
        off: size === 0 && chosen !== label,
        apart: index === 0,
        act: () => choose(label),
      };
    }),
  ];
  const group = chosen ? GROUPS[chosen] : undefined;
  return (
    <>
      <button
        className="topic"
        data-hue={group?.hue}
        aria-haspopup="menu"
        aria-expanded={!!at}
        aria-label={`Topic: ${chosen ?? "All topics"}`}
        onPointerDown={() => (wasOpen.current = !!at)}
        onClick={open}
      >
        <Icon of={group?.icon ?? GridViewIcon} size={15} />
        {chosen ?? "All topics"}
        <Icon of={ArrowDown01Icon} size={14} />
      </button>
      {at && <Menu label="Topic" {...at} items={items} close={close} />}
    </>
  );
}
