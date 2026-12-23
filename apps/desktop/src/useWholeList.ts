// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { useEffect, useState } from "react";

interface Shown {
  /** Only a part of the list is there, to have something to show at once. */
  partial: boolean;
  /** Somebody has scrolled, and the order stays if the list only gets longer. */
  keep: boolean;
  again: () => void;
  grow: () => void;
}

/** Fetches the rest of a list while its beginning is looked at. Returns why that failed, if it did. */
export function useWholeList(fetchRest: () => Promise<void>, { partial, keep, again, grow }: Shown) {
  const [late, setLate] = useState<string>();
  const [arrived, setArrived] = useState(false);
  useEffect(() => {
    if (!partial) return;
    setLate(undefined);
    fetchRest().then(() => setArrived(true), (error) => setLate(String(error)));
  }, [partial, fetchRest]);
  useEffect(() => {
    if (!arrived || !partial) return;
    setArrived(false);
    if (keep) grow();
    else again();
  }, [arrived, partial, keep, again, grow]);
  return late;
}
