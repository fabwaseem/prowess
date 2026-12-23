// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import css from "../app/docs/docs.module.css";
import { DOCS } from "../lib/docs";

export function DocsNav() {
  const here = usePathname();
  return (
    <nav className={css.nav} aria-label="Documentation">
      <ul>
        {DOCS.map(({ slug, title }) => (
          <li key={slug}>
            <Link href={`/docs/${slug}`} aria-current={here === `/docs/${slug}` ? "page" : undefined}>{title}</Link>
          </li>
        ))}
      </ul>
    </nav>
  );
}
