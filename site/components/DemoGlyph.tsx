// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { Item } from "../lib/catalogue";
import css from "./AppDemo.module.css";
import { Icon } from "./Icon";

/** What a thing is about, or else its letters, as in the app. */
export function Glyph({ item: { glyph, hue }, size = 40 }: { item: Item; size?: number }) {
  return (
    <span className={css.glyph} data-hue={hue} style={{ "--size": `${size}px` } as React.CSSProperties} aria-hidden="true">
      {typeof glyph === "string" ? glyph : <Icon icon={glyph} size={Math.round(size * 0.58)} />}
    </span>
  );
}

/** The logo of an agent in the colour of the text around it. */
export function Mono({ id, size = 16 }: { id: string; size?: number }) {
  return <i className={css.mono} style={{ width: size, height: size, maskImage: `url(/logos/mono/${id}.svg)` }} aria-hidden="true" />;
}
