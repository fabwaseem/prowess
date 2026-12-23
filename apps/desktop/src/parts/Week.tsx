// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { ChartUpIcon } from "@hugeicons/core-free-icons";
import { Icon } from "./Icon";

const few = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });

/** How much it has grown, where that is what the list is sorted by. */
export function Week({ of, what }: { of: number; what: "installs" | "stars" }) {
  return (
    <span className="week" title={`${of.toLocaleString()} new ${what} in the last week that was counted`}>
      <Icon of={ChartUpIcon} size={14} />
      +{few.format(of)} in a week
    </span>
  );
}

/** Without the choice that nothing is known for. */
export function known<T extends string>(orders: Record<T, string>, trending: boolean | undefined, order: T): Record<T, string> {
  if (trending || order === "trending") return orders;
  return Object.fromEntries(Object.entries(orders).filter(([id]) => id !== "trending")) as Record<T, string>;
}
