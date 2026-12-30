import { useEffect } from "react";
import { ExportButtons } from "../components/ExportButtons";
import { Prose } from "../components/Prose";
import { Button, ErrorNote, Facts, Page, StateMark } from "../components/ui";
import type { Report } from "../lib/api";
import { modeText, outcomeText, resultText, showDate, stateText } from "../lib/evaluation";
import type { Evaluations } from "../lib/useEvaluations";
import { useReport } from "../lib/useReport";
import { type FindingRef, FindingList } from "./Findings";

interface Props {
  evaluations: Evaluations;
  chosen: string | null;
  open: (evaluation: string | null) => void;
  openFinding: (finding: FindingRef) => void;
}

export function ReportsPage(props: Props) {
  return props.chosen ? <Reading key={props.chosen} {...props} chosen={props.chosen} /> : <All {...props} />;
}

function All({ evaluations: { history, error, reload }, open }: Props) {
  useEffect(() => void reload(), [reload]);
  const ended = history?.filter(({ state }) => state !== "running");
  return (
    <Page title="Relatórios" intro="Leia e exporte o resultado de cada avaliação terminada.">
      {error && <ErrorNote error={error} />}
      {!history && !error && <p className="text-mist">Lendo as avaliações salvas…</p>}
      {ended?.length === 0 && <p className="text-mist">Nenhuma avaliação terminou ainda.</p>}
      {ended && ended.length > 0 && (
        <ul className="divide-y divide-line">
          {ended.map((item) => (
            <li key={item.id}>
              <button type="button" onClick={() => open(item.id)} className="flex w-full gap-4 rounded-md px-2 py-4 text-left transition-colors hover:bg-perch">
                <StateMark state={stateText[item.state].mark} />
                <span className="min-w-0 flex-1">
                  <span className="block break-words font-semibold">{item.target}</span>
                  <span className="mt-1 block text-mist">{stateText[item.state].name}, {showDate(item.createdAt)}.</span>
                  <span className="mt-1 block">{resultText(item)}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </Page>
  );
}

function Reading({ chosen, open, openFinding }: Props & { chosen: string }) {
  const { report, error } = useReport(chosen);
  const back = <Button onClick={() => open(null)}>Todos os relatórios</Button>;
  if (!report) {
    return (
      <Page title="Relatório">
        {error ? <ErrorNote error={error} /> : <p aria-live="polite" className="text-mist">Lendo o relatório…</p>}
        <div>{back}</div>
      </Page>
    );
  }
  return (
    <Page title={report.evaluation.target}>
      <div>{back}</div>
      <Body report={report} openFinding={openFinding} />
      {report.evaluation.state === "running" ? <p className="text-mist">A avaliação está em andamento. Exporte quando ela terminar.</p> : <ExportButtons evaluation={chosen} hasFindings={report.findings.length > 0} />}
    </Page>
  );
}

function Body({ report: { evaluation, sections, findings, coverage }, openFinding }: { report: Report; openFinding: (finding: FindingRef) => void }) {
  const chapters = [
    ["Metodologia", sections.methodology],
    ["Análise técnica", sections.technicalAnalysis],
    ["Recomendações", sections.recommendations],
  ].filter(([, text]) => text);
  return (
    <>
      <Facts items={[
        ["Estado", stateText[evaluation.state].name],
        ["Criada em", showDate(evaluation.createdAt)],
        ["Profundidade", modeText[evaluation.mode].name],
        ["Modelo de IA", evaluation.model],
      ]} />
      <section>
        <h2>Resumo executivo</h2>
        <div className="mt-2">{sections.executiveSummary ? <Prose text={sections.executiveSummary} /> : <p className="max-w-[65ch] text-mist">O Strix escreve o resumo só quando conclui a avaliação. Esta terminou antes.</p>}</div>
      </section>
      <section>
        <h2>Falhas</h2>
        <p className="mt-2 max-w-[65ch]">{resultText(evaluation)}</p>
        <FindingList items={findings.map(({ id, title, severity }) => ({ id, title, severity, evaluation: evaluation.id }))} open={openFinding} />
      </section>
      {chapters.map(([name, text]) => <section key={name}><h2>{name}</h2><div className="mt-2"><Prose text={text ?? ""} /></div></section>)}
      <section>
        <h2>O que foi testado</h2>
        {coverage.length === 0 && <p className="mt-2 max-w-[65ch] text-mist">O Strix não registrou quais áreas testou.</p>}
        <ul className="mt-3 divide-y divide-line">
          {coverage.map((entry, index) => (
            <li key={index} className="py-3">
              <p className="break-words"><span className="font-medium">{entry.surface}</span>, {entry.risk}</p>
              <p className="mt-0.5 text-mist">{outcomeText(entry.outcome)}</p>
              {entry.evidence && <p className="mt-1 max-w-[70ch] break-words">{entry.evidence}</p>}
            </li>
          ))}
        </ul>
      </section>
    </>
  );
}
