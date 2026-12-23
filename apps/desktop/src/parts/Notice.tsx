// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { IconSvgElement } from "@hugeicons/react";
import { Icon } from "./Icon";

interface Props {
  icon: IconSvgElement;
  title: string;
  lines: string[];
  bad?: boolean;
}

export function Notice({ icon, title, lines, bad }: Props) {
  if (lines.length === 0) return null;
  return (
    <section className="notice" data-bad={bad || undefined}>
      <Icon of={icon} size={20} />
      <div>
        <h3>{title}</h3>
        <ul>
          {lines.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </div>
    </section>
  );
}
