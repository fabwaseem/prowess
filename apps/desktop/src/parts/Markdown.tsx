import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";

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
          img: ({ alt }) => <em>{alt || "picture"}</em>,
        }}
      >
        {text.replace(HEADER, "")}
      </ReactMarkdown>
    </div>
  );
}
