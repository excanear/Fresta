import { type FormEvent, useEffect, useState } from "react";
import { Button, ErrorNote, Facts, Page, StateMark } from "../components/ui";
import { type AppError, type Evaluation, type Live, type Mode, type Settings, type TargetKind, api, toAppError } from "../lib/api";
import { modeText, phaseText, resultText, showDate, showTime, stateName, stateText, toolText } from "../lib/evaluation";
import { dollars } from "../lib/format";
import type { Evaluations } from "../lib/useEvaluations";
import { type FindingRef, FindingList } from "./Findings";

export type View = { name: "list" } | { name: "new" } | { name: "detail"; id: string };

interface Props {
  evaluations: Evaluations;
  ready: boolean;
  settings: Settings | null;
  view: View;
  setView: (view: View) => void;
  openDashboard: () => void;
  openFinding: (finding: FindingRef) => void;
  openReport: (id: string) => void;
}

export function EvaluationsPage(props: Props) {
  const { view, evaluations, setView } = props;
  if (view.name === "new") return <NewEvaluation {...props} />;
  if (view.name === "detail") return <Detail key={view.id} id={view.id} evaluations={evaluations} back={() => setView({ name: "list" })} openFinding={props.openFinding} openReport={props.openReport} />;
  return <History {...props} />;
}

function History({ evaluations, setView }: Props) {
  const { history, error, live, reload } = evaluations;
  useEffect(() => void reload(), [reload]);
  return (
    <Page title="Avaliações">
      <Button primary disabled={live !== null} onClick={() => setView({ name: "new" })}>Nova avaliação</Button>
      {live && !history?.some((item) => item.id === live.id) && (
        <p>{phaseText[live.phase]} <button type="button" className="underline underline-offset-4" onClick={() => setView({ name: "detail", id: live.id })}>Acompanhar</button></p>
      )}
      {error && <ErrorNote error={error} />}
      {!history && !error && <p className="text-mist">Lendo as avaliações salvas…</p>}
      {history?.length === 0 && !live && <p className="max-w-[65ch] text-mist">Nenhuma avaliação ainda. Crie uma para o Strix testar um site ou o código de uma pasta.</p>}
      {history && history.length > 0 && (
        <ul className="divide-y divide-line">
          {history.map((saved) => {
            const item = live?.id === saved.id && live.evaluation ? live.evaluation : saved;
            return (
              <li key={item.id}>
                <button type="button" onClick={() => setView({ name: "detail", id: item.id })} className="flex w-full gap-4 rounded-md px-2 py-4 text-left transition-colors hover:bg-perch">
                  <StateMark state={stateText[item.state].mark} />
                  <span className="min-w-0 flex-1">
                    <span className="block break-words font-semibold">{item.target}</span>
                    <span className="mt-1 block text-mist">{stateName(item)}, {showDate(item.createdAt)}. Avaliação {modeText[item.mode].name.toLowerCase()}.</span>
                    <span className="mt-1 block">{resultText(item)}</span>
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </Page>
  );
}

const field = "mt-1.5 w-full rounded-md border border-line bg-perch px-3";
const choice = "flex cursor-pointer items-start gap-3 py-1.5";

function NewEvaluation({ evaluations, ready, settings, setView, openDashboard }: Props) {
  const [kind, setKind] = useState<TargetKind>("web");
  const [address, setAddress] = useState("");
  const [folder, setFolder] = useState("");
  const [mode, setMode] = useState<Mode>("quick");
  const [notes, setNotes] = useState("");
  const [authorized, setAuthorized] = useState(false);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  const { live } = evaluations;
  const target = kind === "web" ? address.trim() : folder;
  // Permission belongs to one target. A different target needs a new confirmation.
  useEffect(() => setAuthorized(false), [target]);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setStarting(true);
    setError(null);
    try {
      setView({ name: "detail", id: await api.startEvaluation({ kind, target, mode, notes, authorized }) });
    } catch (reason) {
      setError(toAppError(reason));
      setStarting(false);
    }
  };
  const pick = async () => {
    try {
      const chosen = await api.chooseFolder();
      if (chosen) setFolder(chosen);
    } catch (reason) {
      setError(toAppError(reason));
    }
  };

  if (!starting && live) {
    return (
      <Page title="Nova avaliação" intro="Só uma avaliação roda por vez.">
        <Button primary onClick={() => setView({ name: "detail", id: live.id })}>Acompanhar a avaliação em andamento</Button>
      </Page>
    );
  }
  return (
    <Page title="Nova avaliação">
      {!ready && !starting && (
        <div className="border-l-4 border-amber bg-perch px-4 py-3">
          <p>O ambiente ainda não está pronto, então a avaliação não pode começar.</p>
          <Button className="mt-3" onClick={openDashboard}>Ver o que falta</Button>
        </div>
      )}
      <form onSubmit={submit}>
        <fieldset disabled={starting} className="space-y-8">
          <fieldset>
            <legend className="text-lg font-semibold">O que avaliar</legend>
            <div className="mt-3">
              <label className={choice}><input type="radio" name="kind" className="mt-1 size-4 accent-bone" checked={kind === "web"} onChange={() => setKind("web")} />Um site ou aplicação web</label>
              <label className={choice}><input type="radio" name="kind" className="mt-1 size-4 accent-bone" checked={kind === "folder"} onChange={() => setKind("folder")} />O código de uma pasta</label>
            </div>
            {kind === "web" ? (
              <div className="mt-3 max-w-xl">
                <label htmlFor="target" className="font-medium">Endereço</label>
                <input id="target" required value={address} onChange={(event) => setAddress(event.target.value)} spellCheck={false} autoComplete="off" placeholder="https://" className={`${field} h-10`} />
              </div>
            ) : (
              <div className="mt-3 max-w-xl">
                <Button onClick={() => void pick()}>Escolher pasta</Button>
                {folder && <p className="mt-3 break-all">{folder}</p>}
                <p className="mt-2 text-mist">O Strix trabalha em uma cópia. Seus arquivos não são alterados. Limite de 2 GB.</p>
              </div>
            )}
          </fieldset>
          <fieldset>
            <legend className="text-lg font-semibold">Profundidade</legend>
            <div className="mt-3">
              {(Object.keys(modeText) as Mode[]).map((id) => (
                <label key={id} className={choice}>
                  <input type="radio" name="mode" className="mt-1 size-4 accent-bone" checked={mode === id} onChange={() => setMode(id)} />
                  <span>{modeText[id].name}<span className="block text-mist">{modeText[id].detail}</span></span>
                </label>
              ))}
            </div>
          </fieldset>
          <div className="max-w-xl">
            <label htmlFor="notes" className="text-lg font-semibold">Orientações (opcional)</label>
            <textarea id="notes" rows={4} maxLength={4000} value={notes} onChange={(event) => setNotes(event.target.value)} aria-describedby="notes-help" className={`${field} resize-y py-2`} />
            <p id="notes-help" className="mt-2 text-mist">Por exemplo, contas de teste ou áreas que não devem ser tocadas. O texto fica salvo sem criptografia no Ubuntu.</p>
          </div>
          <div className="max-w-[70ch] border-t border-line pt-6">
            <p>O Strix executa ataques reais contra o alvo e pode alterar dados. Ele recebe a ordem de testar só este alvo, mas o aplicativo não bloqueia o acesso dele à rede.</p>
            {settings?.provider === "openrouter" && <p className="mt-3">A IA é externa: o que o Strix ler do alvo será enviado ao OpenRouter ({settings.externalModel}). {settings.externalModel?.endsWith(":free") ? "Como o modelo é gratuito, esses dados podem ser usados para treino. Avalie só código público ou de teste." : `Limite de gasto: ${dollars(settings.budgetUsd)}.`}</p>}
            <label className={`${choice} mt-3 font-medium`}>
              <input type="checkbox" required className="mt-1 size-4 shrink-0 accent-bone" disabled={!target} checked={authorized} onChange={(event) => setAuthorized(event.target.checked)} />
              <span className="min-w-0 break-words">Sou responsável por {target || "este alvo"} ou tenho autorização para testá-lo.</span>
            </label>
          </div>
        </fieldset>
        {error && <div className="mt-6"><ErrorNote error={error} /></div>}
        <div className="mt-6 flex flex-wrap items-center gap-3">
          <Button type="submit" primary disabled={starting || !ready || !authorized || !target}>Iniciar avaliação</Button>
          {starting ? <Button onClick={() => void api.stopEvaluation()}>Cancelar</Button> : <Button onClick={() => setView({ name: "list" })}>Voltar</Button>}
          <p aria-live="polite" className="text-mist">{starting && (live ? phaseText[live.phase] : "Verificando o ambiente…")}</p>
        </div>
      </form>
    </Page>
  );
}

function Detail({ id, evaluations, back, openFinding, openReport }: { id: string; evaluations: Evaluations; back: () => void } & Pick<Props, "openFinding" | "openReport">) {
  const live = evaluations.live?.id === id ? evaluations.live : null;
  const busy = evaluations.live !== null;
  const [saved, setSaved] = useState<Evaluation | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [resuming, setResuming] = useState(false);
  const running = live !== null;
  const report = live?.evaluation;
  // Keeps the last report on screen until the saved result arrives.
  const [last, setLast] = useState<Evaluation | null>(null);
  useEffect(() => { if (report) setLast(report); }, [report]);

  useEffect(() => {
    if (running) {
      setSaved(null);
      return;
    }
    let gone = false;
    api.showEvaluation(id).then((found) => { if (!gone) setSaved(found); }, (reason) => { if (!gone) setError(toAppError(reason)); });
    return () => { gone = true; };
  }, [id, running]);

  const resume = async () => {
    setResuming(true);
    setError(null);
    try {
      await api.resumeEvaluation(id);
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setResuming(false);
    }
  };

  const item = report ?? (running ? last : saved ?? last);
  if (!item) {
    return (
      <Page title="Avaliação">
        {error ? <ErrorNote error={error} /> : <p aria-live="polite" className="text-mist">{live && live.phase !== "running" ? phaseText[live.phase] : "Lendo a avaliação…"}</p>}
        <div className="flex gap-3">
          <Button onClick={back}>Voltar</Button>
          {live && <Button disabled={live.phase === "stopping"} onClick={() => void api.stopEvaluation()}>Parar</Button>}
        </div>
      </Page>
    );
  }
  const settling = !live && !saved;
  const status = live ? liveText(live, item) : settling ? (error ? "Não foi possível confirmar o resultado." : "Salvando o resultado…") : stateName(item);
  return (
    <Page title={item.target}>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-4">
        <p aria-live="polite" className="flex items-center gap-3"><StateMark state={live || settling ? "checking" : stateText[item.state].mark} />{status}</p>
        <div className="flex gap-3">
          {live && <Button disabled={live.phase === "stopping"} onClick={() => void api.stopEvaluation()}>Parar</Button>}
          {!live && !settling && item.canResume && <Button primary disabled={busy || resuming} onClick={() => void resume()}>Retomar</Button>}
          {!live && !settling && <Button onClick={() => openReport(id)}>Ver relatório</Button>}
          <Button onClick={back}>Voltar</Button>
        </div>
      </div>
      {error && <ErrorNote error={error} />}
      {live && !live.aiResponding && live.phase === "running" && (
        <ErrorNote error={{ code: "unreachable", message: "A IA parou de responder.", hint: "O Strix tenta de novo por alguns minutos. Confira se o Ollama está ligado. Se a avaliação terminar por isso, você poderá retomar." }} />
      )}
      {!live && item.state === "stopped" && item.outOfMemory && (
        <ErrorNote error={{ code: "model_load_failed", message: "A avaliação parou porque a memória do computador acabou.", hint: `Feche outros programas ou escolha um modelo menor.${item.canResume ? " O progresso está salvo, e você pode retomar." : ""}` }} />
      )}
      {!live && item.state === "stopped" && item.outOfBudget && (
        <ErrorNote error={{ code: "budget", message: `A avaliação parou no limite de gasto, com ${dollars(item.cost)} usados.`, hint: item.canResume ? "O progresso está salvo. Retomar libera mais uma vez o valor do limite, que você pode mudar em Modelos de IA." : null }} />
      )}
      {!live && item.state === "stopped" && item.outOfRequests && (
        <ErrorNote error={{ code: "requests", message: "O OpenRouter parou de aceitar pedidos.", hint: `${item.model.endsWith(":free") ? "Os pedidos gratuitos do dia podem ter acabado, e nesse caso voltam às 21h, no horário de Brasília. Também pode ser excesso de uso do modelo agora." : "O modelo pode estar com excesso de uso agora. Tente mais tarde."}${item.canResume ? " O progresso está salvo, e você pode retomar." : ""}` }} />
      )}
      {!live && item.state === "failed" && item.model.startsWith("openrouter/") && <p className="max-w-[65ch]">Confira também se ainda há créditos na sua conta do OpenRouter.</p>}
      {!live && item.state === "failed" && <p className="max-w-[65ch]">O Strix terminou antes de concluir.{item.canResume ? " O progresso está salvo, e você pode retomar." : ""} Os detalhes técnicos abaixo mostram as últimas mensagens dele.</p>}
      {!live && item.state === "interrupted" && <p className="max-w-[65ch]">O aplicativo ou o computador foi desligado durante a avaliação.{item.canResume ? " O progresso está salvo, e você pode retomar." : ""}</p>}
      <section>
        <h2>Falhas</h2>
        <p className="mt-2 max-w-[65ch]">{resultText(item)}</p>
        <FindingList items={item.findings.map((finding) => ({ ...finding, evaluation: id }))} open={openFinding} />
      </section>
      <Activity item={item} running={running} />
      <section>
        <h2>Sobre esta avaliação</h2>
        <Facts items={[
          ["Profundidade", modeText[item.mode].name],
          ["Modelo de IA", item.model],
          ["Criada em", showDate(item.createdAt)],
          ...(item.endedAt && !live ? [["Terminou em", showDate(item.endedAt)] as [string, string]] : []),
          ["Pedidos à IA", item.requests.toLocaleString("pt-BR")],
          ["Tokens", item.tokens.toLocaleString("pt-BR")],
          ...(item.cost > 0 ? [["Gasto com IA", dollars(item.cost)] as [string, string]] : []),
          ["Orientações", item.notes || "Nenhuma"],
        ]} />
      </section>
      {item.technical && (
        <details>
          <summary className="cursor-pointer font-medium">Detalhes técnicos</summary>
          <pre className="mt-3 max-h-80 overflow-auto whitespace-pre-wrap break-words bg-perch p-4 text-sm">{item.technical}</pre>
        </details>
      )}
    </Page>
  );
}

function liveText(live: Live, item: Evaluation): string {
  if (live.phase !== "running") return phaseText[live.phase];
  return item.requests === 0 ? "Preparando o ambiente isolado e esperando a primeira resposta da IA…" : phaseText.running;
}

function Activity({ item, running }: { item: Evaluation; running: boolean }) {
  if (item.activity.length === 0 && !running) return null;
  return (
    <section>
      <h2>{running ? "O que o Strix está fazendo" : "Últimas ações do Strix"}</h2>
      {item.activity.length === 0 && <p className="mt-2 max-w-[65ch] text-mist">Nenhuma ação ainda. Em uma IA local, a primeira resposta pode levar vários minutos.</p>}
      <ol className="mt-3 max-h-96 overflow-y-auto" tabIndex={0} aria-label="Ações, da mais recente para a mais antiga">
        {item.activity.map((step) => (
          <li key={step.id} className="flex gap-6 py-2">
            <time className="w-20 shrink-0 tabular-nums text-mist">{showTime(step.when)}</time>
            <div className="min-w-0">
              <p>{toolText(step.tool)}{item.agents.length > 1 && step.agent && <span className="text-mist"> ({step.agent})</span>}</p>
              {step.text && <p className="mt-0.5 line-clamp-2 break-all text-mist">{step.text}</p>}
            </div>
          </li>
        ))}
      </ol>
    </section>
  );
}
