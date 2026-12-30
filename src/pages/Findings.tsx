import { useEffect, useState } from "react";
import { ExportButtons } from "../components/ExportButtons";
import { Code, Prose } from "../components/Prose";
import { Button, ErrorNote, Facts, Page } from "../components/ui";
import type { Evaluation, Finding } from "../lib/api";
import { bySeverity, confidenceText, effortText, severityText, showDate } from "../lib/evaluation";
import type { Evaluations } from "../lib/useEvaluations";
import { useReport } from "../lib/useReport";

export interface FindingRef {
  evaluation: string;
  id: string;
}

interface Item extends FindingRef {
  title: string;
  severity: string;
  origin?: string;
}

interface Props {
  evaluations: Evaluations;
  chosen: FindingRef | null;
  open: (finding: FindingRef | null) => void;
  openReport: (evaluation: string) => void;
}

const colors: Record<string, string> = { critical: "text-coral", high: "text-coral", medium: "text-amber" };

export function Severity({ value }: { value: string }) {
  return <span className={`font-medium ${colors[value.toLowerCase()] ?? "text-mist"}`}>{severityText(value)}</span>;
}

export function FindingList({ items, open }: { items: Item[]; open: (finding: FindingRef) => void }) {
  if (items.length === 0) return null;
  return (
    <ul className="mt-3 divide-y divide-line">
      {bySeverity(items).map((item) => (
        <li key={`${item.evaluation} ${item.id}`}>
          <button type="button" onClick={() => open({ evaluation: item.evaluation, id: item.id })} className="flex w-full gap-6 rounded-md px-2 py-3 text-left transition-colors hover:bg-perch">
            <span className="w-32 shrink-0"><Severity value={item.severity} /></span>
            <span className="min-w-0 break-words">{item.title}{item.origin && <span className="mt-0.5 block text-mist">{item.origin}</span>}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}

export function FindingsPage(props: Props) {
  return props.chosen ? <Detail key={`${props.chosen.evaluation} ${props.chosen.id}`} {...props} chosen={props.chosen} /> : <All {...props} />;
}

const picker = "mt-1.5 block h-10 max-w-xs rounded-md border border-line bg-perch px-3";

function All({ evaluations: { history, error, live, reload }, open }: Props) {
  const [severity, setSeverity] = useState("");
  const [target, setTarget] = useState("");
  useEffect(() => void reload(), [reload]);
  const current = (history ?? []).map((saved): Evaluation => (live?.id === saved.id && live.evaluation ? live.evaluation : saved));
  const items: (Item & { target: string })[] = current.flatMap((evaluation) => evaluation.findings.map((finding) => ({ ...finding, evaluation: evaluation.id, target: evaluation.target, origin: `${evaluation.target}, ${showDate(evaluation.createdAt)}` })));
  const severities = [...new Set(bySeverity(items).map((item) => item.severity.toLowerCase()))];
  const targets = [...new Set(items.map((item) => item.target))];
  const shown = items.filter((item) => (!severity || item.severity.toLowerCase() === severity) && (!target || item.target === target));
  return (
    <Page title="Vulnerabilidades" intro="Tudo o que o Strix registrou, de todas as avaliações. A IA pode errar, então confirme cada falha antes de agir.">
      {error && <ErrorNote error={error} />}
      {!history && !error && <p className="text-mist">Lendo as avaliações salvas…</p>}
      {history && items.length === 0 && <p className="max-w-[65ch] text-mist">Nenhuma falha registrada até agora. Isso não prova que os alvos são seguros.</p>}
      {items.length > 0 && (
        <div>
          <div className="flex flex-wrap gap-6">
            <label className="font-medium">Gravidade
              <select className={picker} value={severity} onChange={(event) => setSeverity(event.target.value)}><option value="">Todas</option>{severities.map((value) => <option key={value} value={value}>{severityText(value)}</option>)}</select>
            </label>
            <label className="min-w-0 font-medium">Alvo
              <select className={picker} value={target} onChange={(event) => setTarget(event.target.value)}><option value="">Todos</option>{targets.map((value) => <option key={value} value={value}>{value}</option>)}</select>
            </label>
          </div>
          <p aria-live="polite" className="mt-5 text-mist">{shown.length === 1 ? "1 falha" : `${shown.length} falhas`}</p>
          <FindingList items={shown} open={open} />
        </div>
      )}
    </Page>
  );
}

function Detail({ chosen, open, openReport }: Props & { chosen: FindingRef }) {
  const { report, error } = useReport(chosen.evaluation);
  const finding = report?.findings.find(({ id }) => id === chosen.id);
  const actions = (
    <div className="flex flex-wrap gap-3">
      <Button onClick={() => openReport(chosen.evaluation)}>Ver relatório</Button>
      <Button onClick={() => open(null)}>Todas as falhas</Button>
    </div>
  );
  if (!report || !finding) {
    return (
      <Page title="Falha">
        {error ? <ErrorNote error={error} /> : <p aria-live="polite" className="text-mist">{report ? "O Strix retirou esta falha." : "Lendo a falha…"}</p>}
        {actions}
      </Page>
    );
  }
  return (
    <Page title={finding.title}>
      {actions}
      <FindingFacts finding={finding} />
      <FindingText finding={finding} />
      {report.evaluation.state !== "running" && <ExportButtons evaluation={chosen.evaluation} hasFindings />}
    </Page>
  );
}

function FindingFacts({ finding }: { finding: Finding }) {
  const facts: [string, string][] = [
    ["Alvo", finding.target],
    ["Caminho", [finding.method, finding.endpoint].filter(Boolean).join(" ")],
    ["Pacote", finding.package],
    ["Versão corrigida", finding.fixedVersion],
    ["CVSS", finding.cvss],
    ["CWE", finding.cwe],
    ["CVE", finding.cve],
    ["Confiança", confidenceText(finding.confidence)],
    ["Esforço de correção", effortText(finding.fixEffort)],
  ];
  return <Facts items={[["Gravidade", <Severity key="severity" value={finding.severity} />], ...facts.filter(([, value]) => value)]} />;
}

function Section({ title, text }: { title: string; text: string }) {
  if (!text) return null;
  return <section><h2>{title}</h2><div className="mt-2"><Prose text={text} /></div></section>;
}

function FindingText({ finding }: { finding: Finding }) {
  return (
    <>
      <Section title="Descrição" text={finding.description} />
      <Section title="Impacto" text={finding.impact} />
      <Section title="Como corrigir" text={finding.remediationSteps} />
      {finding.locations.length > 0 && (
        <section>
          <h2>No código</h2>
          {finding.locations.map((place, index) => (
            <div key={index} className="mt-4 space-y-3">
              <p className="break-all font-medium">{place.file}{place.line !== null && `, linha ${place.line}`}</p>
              {place.snippet && <Code>{place.snippet}</Code>}
              {place.before && <><p>Antes</p><Code>{place.before}</Code></>}
              {place.after && <><p>Depois</p><Code>{place.after}</Code></>}
            </div>
          ))}
        </section>
      )}
      <Section title="Evidência" text={finding.evidence} />
      {(finding.pocDescription || finding.pocScriptCode) && (
        <section>
          <h2>Como reproduzir</h2>
          <div className="mt-2 space-y-3">
            {finding.pocDescription && <Prose text={finding.pocDescription} />}
            {finding.pocScriptCode && <Code>{finding.pocScriptCode}</Code>}
          </div>
        </section>
      )}
      <Section title="Análise técnica" text={finding.technicalAnalysis} />
      <Section title="O que contradiz esta falha" text={finding.counterevidence} />
      <Section title="O que mudaria a gravidade" text={finding.severityChangeConditions} />
      <Section title="Suposições" text={finding.assumptions} />
      <Section title="Como conferir a correção" text={finding.fixVerification} />
    </>
  );
}
