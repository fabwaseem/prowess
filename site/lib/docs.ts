// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { REPOSITORY } from "./release.ts";

export type Doc = { slug: string; file: string; title: string; about: string };

/** The guides of the repository, in the order in which somebody needs them. */
export const DOCS: Doc[] = [
  { slug: "first-steps", file: "docs/GUIDE.md", title: "First steps", about: "Find, install and check skills, MCP servers and plugins, and go back." },
  { slug: "write-a-skill", file: "docs/WRITING.md", title: "Write, test and publish a skill", about: "From an empty folder to a version that others install." },
  { slug: "commands", file: "docs/COMMANDS.md", title: "Commands", about: "Every command of the terminal, with its options." },
  { slug: "project-file", file: "docs/PROJECT-FILE.md", title: "Project file and policies", about: "The same skills, servers and plugins for a whole team, and rules for them." },
  { slug: "compatibility", file: "COMPATIBILITY.md", title: "Compatibility", about: "What works with which agent, and how that was tested." },
  { slug: "security", file: "SECURITY.md", title: "Security", about: "What Prowess protects against, and what it cannot." },
  { slug: "json", file: "API.md", title: "Exit codes and JSON", about: "For scripts and other programs." },
  { slug: "links", file: "docs/LINKS.md", title: "Links that open Prowess", about: "A button on your website that shows a skill in the app." },
];

/** A link in `file` as it has to be on the website: a page here if there is one, or else the file on GitHub. */
export function linkFrom(file: string, to: string): string {
  if (/^([a-z][a-z+.-]*:|#|\/\/)/i.test(to)) return to;
  const { pathname, hash } = new URL(to, `https://x.invalid/${file}`);
  const path = pathname.slice(1);
  const page = DOCS.find((doc) => doc.file === path);
  return page ? `/docs/${page.slug}${hash}` : `${REPOSITORY}/blob/main/${path}${hash}`;
}

/** The text without its title, which the page shows itself. */
export const withoutTitle = (text: string) => text.replace(/^# .*\r?\n/, "");

/** The headings of the second level, for the list beside the text. */
export function headings(text: string): string[] {
  const outside = text.split(/^```.*$/m).filter((_, at) => at % 2 === 0);
  return outside.flatMap((part) => [...part.matchAll(/^## (.+?)\r?$/gm)].map(([, name]) => name!.replaceAll("`", "")));
}
