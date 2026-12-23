// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import Markdown from "react-markdown";
import rehypeSlug from "rehype-slug";
import remarkGfm from "remark-gfm";
import { DOCS, headings, linkFrom, withoutTitle } from "../../../lib/docs";
import { REPOSITORY } from "../../../lib/release";
import css from "../docs.module.css";

type Props = { params: Promise<{ page: string }> };

/** Only these, and all of them when the site is built: the texts are not there later. */
export const dynamicParams = false;
export const generateStaticParams = () => DOCS.map(({ slug }) => ({ page: slug }));

const find = async (params: Props["params"]) => {
  const { page } = await params;
  return DOCS.find(({ slug }) => slug === page) ?? notFound();
};

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { title, about, slug } = await find(params);
  const url = `/docs/${slug}`;
  return { title: `${title} · Prowess`, description: about, alternates: { canonical: url }, openGraph: { title, description: about, url } };
}

export default async function Page({ params }: Props) {
  const { file, title } = await find(params);
  const text = await readFile(join(process.cwd(), "..", file), "utf8");
  const parts = headings(text);
  return (
    <article className={css.text}>
      <h1>{title}</h1>
      {parts.length > 2 && (
        <details className={css.parts} open={parts.length < 12}>
          <summary>On this page</summary>
          <Markdown rehypePlugins={[]}>{parts.map((name) => `- [${name}](#${anchor(name)})`).join("\n")}</Markdown>
        </details>
      )}
      <Markdown
        remarkPlugins={[remarkGfm]}
        rehypePlugins={[rehypeSlug]}
        components={{
          a: ({ href = "", children }) => <a href={linkFrom(file, href)}>{children}</a>,
          // Wide ones scroll by themselves, also with the keyboard.
          table: ({ children }) => <div className={css.table} tabIndex={0} role="region" aria-label="Table"><table>{children}</table></div>,
          pre: ({ children }) => <pre tabIndex={0}>{children}</pre>,
        }}
      >
        {withoutTitle(text)}
      </Markdown>
      <p className="small">
        <a className="link" href={`${REPOSITORY}/edit/main/${file}`}>Improve this page</a>
      </p>
    </article>
  );
}

/** As `rehype-slug` makes them, for headings that are there once. */
const anchor = (name: string) => name.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, "").replaceAll(" ", "-");
