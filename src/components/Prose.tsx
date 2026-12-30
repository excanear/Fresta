import type { ReactNode } from "react";
import { parseInline, parseMarkdown } from "../lib/markdown";

export function Code({ children }: { children: string }) {
  return <pre tabIndex={0} className="max-h-96 overflow-auto rounded-md bg-perch p-4 font-mono text-sm">{children}</pre>;
}

function Inline({ text }: { text: string }): ReactNode {
  return parseInline(text).map((part, index) =>
    part.kind === "code" ? <code key={index} className="rounded bg-perch px-1 font-mono text-[0.9em]">{part.text}</code>
      : part.kind === "bold" ? <strong key={index}>{part.text}</strong>
      : part.text);
}

/** Text written by the AI. It becomes plain elements, never HTML. */
export function Prose({ text }: { text: string }) {
  return (
    <div className="max-w-[70ch] space-y-3 break-words">
      {parseMarkdown(text).map((block, index) => {
        if (block.kind === "code") return <Code key={index}>{block.text}</Code>;
        if (block.kind === "heading") return <p key={index} className="pt-2 font-semibold"><Inline text={block.text} /></p>;
        if (block.kind === "text") return <p key={index} className="whitespace-pre-line"><Inline text={block.text} /></p>;
        const items = block.items.map((item, position) => <li key={position}><Inline text={item} /></li>);
        return block.ordered ? <ol key={index} className="list-decimal space-y-1 pl-6">{items}</ol> : <ul key={index} className="list-disc space-y-1 pl-6">{items}</ul>;
      })}
    </div>
  );
}
