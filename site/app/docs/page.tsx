// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import type { Metadata } from "next";
import Link from "next/link";
import { DOCS } from "../../lib/docs";
import css from "./docs.module.css";

const title = "Documentation of Prowess";
const description = "How to manage skills, MCP servers and plugins for AI coding agents with Prowess: first steps, writing a skill, commands, project files and security.";
export const metadata: Metadata = { title, description, alternates: { canonical: "/docs" }, openGraph: { title, description, url: "/docs" } };

export default function Docs() {
  return (
    <>
      <h1>Documentation</h1>
      <ul className={css.list}>
        {DOCS.map(({ slug, title, about }) => (
          <li key={slug}>
            <Link href={`/docs/${slug}`}>
              <b>{title}</b>
              <span>{about}</span>
            </Link>
          </li>
        ))}
      </ul>
    </>
  );
}
