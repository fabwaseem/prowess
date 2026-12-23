// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { ReactNode } from "react";
import { Mark } from "./Glyph";

export function Empty({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="empty">
      <Mark size={64} />
      <h2>{title}</h2>
      {children}
    </div>
  );
}
