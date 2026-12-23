// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { Code } from "./Code";

const HEADER = /^---\r?\n[\s\S]*?\r?\n---\r?\n/;

/** Reads like a page, but leads nowhere: links and pictures stay words. */
export function Markdown({ text }: { text: string }) {
  return (
    <div className="prose">
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        components={{
          a: ({ children, href }) => (
            <span className="link" title={href}>
              {children}
            </span>
          ),
          code: ({ children, className }) => (
            <code>
              <Code text={String(children ?? "")} language={/language-([\w+#-]+)/.exec(className ?? "")?.[1]?.toLowerCase()} />
            </code>
          ),
          img: ({ alt }) => <em>{alt || "picture"}</em>,
        }}
      >
        {text.replace(HEADER, "")}
      </ReactMarkdown>
    </div>
  );
}
