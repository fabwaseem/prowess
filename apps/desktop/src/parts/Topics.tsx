// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { GridViewIcon } from "@hugeicons/core-free-icons";
import { GROUPS } from "../topics";
import { DropDown } from "./DropDown";
import { Icon } from "./Icon";
import type { MenuItem } from "./Menu";

interface Props {
  /** How many each topic has now. */
  sizes: ReadonlyMap<string, number>;
  total: number;
  chosen?: string;
  choose: (group?: string) => void;
}

/** What the skills are about, as a list that drops down. */
export function Topics({ sizes, total, chosen, choose }: Props) {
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
    <DropDown
      label="Topic"
      chosen={chosen ?? "All topics"}
      hue={group?.hue}
      icon={<Icon of={group?.icon ?? GridViewIcon} size={15} />}
      items={items}
    />
  );
}
