import type { ButtonHTMLAttributes, ReactNode } from "react";
import type { AppError } from "../lib/api";
import type { LinkState } from "../lib/chain";

export function Page({ title, intro, children }: { title: string; intro?: string; children: ReactNode }) {
  return (
    <div className="mx-auto max-w-4xl px-6 py-8 lg:px-10 lg:py-10">
      <h1 id="page-title" tabIndex={-1}>{title}</h1>
      {intro && <p className="mt-2 max-w-[65ch] text-mist">{intro}</p>}
      <div className="mt-8 space-y-10">{children}</div>
    </div>
  );
}

export function Button({ primary = false, className = "", ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { primary?: boolean }) {
  const look = primary ? "bg-bone text-night hover:bg-white" : "border border-line hover:bg-raised";
  return <button type="button" className={`h-10 shrink-0 rounded-md px-4 font-medium transition-colors disabled:cursor-default disabled:opacity-55 ${look} ${className}`} {...rest} />;
}

const marks: Record<LinkState, { label: string; color: string; path: ReactNode }> = {
  ready: { label: "Pronto", color: "text-sage", path: <path d="m5.5 10.5 3 3 6-7" /> },
  attention: { label: "Precisa de atenção", color: "text-amber", path: <path d="M10 5v6m0 3.4v.1" /> },
  checking: { label: "Verificando", color: "text-mist", path: <path d="M6 10h.1m3.9 0h.1m3.9 0h.1" /> },
  unavailable: { label: "Depende de outro componente", color: "text-mist", path: <path d="M6.5 10h7" /> },
};

/** Shape and text carry the state too, so it never depends on color alone. */
export function StateMark({ state }: { state: LinkState }) {
  const mark = marks[state];
  return (
    <svg viewBox="0 0 20 20" role="img" aria-label={mark.label} className={`size-6 shrink-0 rounded-full bg-night ${mark.color}`} fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round">
      <circle cx="10" cy="10" r="8.75" strokeDasharray={state === "unavailable" ? "2.5 3" : undefined} />
      {mark.path}
    </svg>
  );
}

export function ErrorNote({ error }: { error: AppError }) {
  return (
    <div role="alert" className="border-l-4 border-coral bg-perch px-4 py-3">
      <p className="font-medium">{error.message}</p>
      {error.hint && <p className="mt-1 max-w-[70ch] text-mist">{error.hint}</p>}
    </div>
  );
}

export function Facts({ items }: { items: [string, ReactNode][] }) {
  return (
    <dl className="mt-4 grid gap-x-8 gap-y-3 sm:grid-cols-[11rem_1fr]">
      {items.map(([name, value]) => (
        <div key={name} className="contents">
          <dt className="text-mist">{name}</dt>
          <dd className="min-w-0 break-words tabular-nums max-sm:-mt-2">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
