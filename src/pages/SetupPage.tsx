import { useEffect, useState } from "react";
import { Button, ErrorNote, Page, StateMark } from "../components/ui";
import { type AppError, type SetupOverview, type SetupProgress, api, toAppError } from "../lib/api";
import type { LinkState } from "../lib/chain";
import { gigabytes } from "../lib/format";
import { activityText, downloadTotal, missing, stepText } from "../lib/setup";
import type { Setup } from "../lib/useSetup";
import type { PageId } from "./registry";

export function SetupPage({ setup, open }: { setup: Setup; open: (page: PageId) => void }) {
  const { overview, progress, running, look } = setup;
  useEffect(() => void look(), [look]);
  const [accepted, setAccepted] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  const attempt = async (work: () => Promise<unknown>) => {
    setError(null);
    try {
      await work();
    } catch (reason) {
      setError(toAppError(reason));
    }
  };
  if (!overview) {
    return (
      <Page title="Preparar este computador">
        {setup.error ? <ErrorNote error={setup.error} /> : <p aria-live="polite" className="text-mist">Verificando o que já está instalado…</p>}
      </Page>
    );
  }
  const left = missing(overview);
  const restart = !running && overview.restartNeeded;
  const blocked = left.some(({ state }) => state === "blocked");
  const needsLicense = left.some(({ step }) => step === "docker");
  return (
    <Page title={restart ? "Reinicie para continuar" : left.length === 0 && !running ? "Tudo instalado" : "Preparar este computador"} intro={left.length > 0 && !restart ? "O aplicativo baixa cada componente do site oficial, confere se é o original e instala." : undefined}>
      {restart && (
        <section>
          <p className="max-w-[65ch]">O Windows ativou o suporte ao Linux e precisa reiniciar. Salve seus trabalhos abertos. O Fresta Intelligence abre sozinho depois, e você continua daqui.</p>
          <Button primary className="mt-4" onClick={() => void attempt(api.restartWindows)}>Reiniciar agora</Button>
        </section>
      )}
      {running && progress && <Working progress={progress} />}
      {!running && progress?.outcome === "failed" && progress.error && <ErrorNote error={progress.error} />}
      {!running && progress?.outcome === "cancelled" && <p role="status">A instalação foi pausada. Ela continua de onde parou.</p>}
      {error && <ErrorNote error={error} />}
      <Steps overview={overview} progress={running ? progress : null} />
      {!running && !restart && left.length > 0 && (
        <section>
          {downloadTotal(overview) > 0 && <p>Download de cerca de {gigabytes(downloadTotal(overview))}. Você pode pausar e continuar depois.</p>}
          {needsLicense && (
            <div className="mt-4 max-w-[65ch]">
              <p className="text-mist">O Docker Desktop é gratuito para uso pessoal, ensino e empresas pequenas. Empresas com mais de 250 funcionários ou mais de US$ 10 milhões de receita anual precisam pagar.</p>
              <label className="mt-3 flex cursor-pointer items-start gap-3">
                <input type="checkbox" className="mt-1 size-4 shrink-0 accent-bone" checked={accepted} onChange={(event) => setAccepted(event.target.checked)} />
                Li e aceito a licença do Docker Desktop
              </label>
              <button type="button" className="mt-2 pl-7 underline underline-offset-4" onClick={() => void attempt(api.openDockerLicense)}>Abrir a licença no navegador</button>
            </div>
          )}
          {left.some(({ step }) => step === "ollama") && (
            <p className="mt-4 max-w-[65ch] text-mist">O Ollama só é necessário para rodar a IA nas suas máquinas. Se este computador não for forte, <button type="button" className="text-bone underline underline-offset-4" onClick={() => open("models")}>use uma IA externa</button> e ele sai desta lista.</p>
          )}
          <div className="mt-6 flex flex-wrap gap-3">
            <Button primary disabled={blocked || (needsLicense && !accepted)} onClick={() => void attempt(() => setup.start(accepted))}>{progress ? "Continuar" : downloadTotal(overview) > 0 ? "Instalar" : "Conferir"}</Button>
            <Button onClick={() => void setup.look()}>Verificar de novo</Button>
          </div>
        </section>
      )}
      {!running && left.length === 0 && (
        <section>
          <p>Falta só configurar a IA, se ainda não configurou.</p>
          <div className="mt-4 flex flex-wrap gap-3">
            <Button primary onClick={() => open("models")}>Escolher modelo</Button>
            <Button onClick={() => open("dashboard")}>Ir para o Dashboard</Button>
          </div>
        </section>
      )}
    </Page>
  );
}

function Working({ progress }: { progress: SetupProgress }) {
  const { activity, doneBytes, totalBytes } = progress;
  const known = activity === "downloading" && totalBytes > 0;
  return (
    <section className="rounded-md bg-perch p-4">
      <div className="flex min-h-10 flex-wrap items-center justify-between gap-3">
        <p>{activityText(progress)}</p>
        {activity === "downloading" && <Button onClick={() => void api.cancelSetup()}>Pausar</Button>}
      </div>
      <progress aria-label="Instalação" className="mt-3 h-2 w-full" max={known ? totalBytes : 1} value={known ? doneBytes : undefined} />
      <p className="mt-2 text-mist">Deixe o aplicativo aberto até terminar.</p>
    </section>
  );
}

function Steps({ overview, progress }: { overview: SetupOverview; progress: SetupProgress | null }) {
  const current = overview.steps.findIndex(({ step }) => step === progress?.step);
  return (
    <ol className="divide-y divide-line">
      {overview.steps.map(({ step, state, downloadBytes, problem }, index) => {
        // While working, everything before the current step has just been finished.
        const done = state === "done" || index < current;
        const mark: LinkState = progress?.step === step ? "checking" : done ? "ready" : state === "blocked" ? "attention" : "unavailable";
        return (
          <li key={step} className="flex gap-4 py-4">
            <StateMark state={mark} />
            <div className="min-w-0">
              <h2 className="leading-6">{stepText[step].name}</h2>
              <p className="mt-1 max-w-[65ch] text-mist">{done ? "Instalado." : state === "unchecked" ? "O Docker está parado. O assistente vai iniciá-lo para conferir." : state === "needed" && downloadBytes === 0 ? "Já foi baixada. Falta o Ubuntu conseguir usar o Docker." : `${stepText[step].detail} Download: ${gigabytes(downloadBytes)}.`}</p>
              {problem && <p className="mt-1 max-w-[65ch]">{problem.message} {problem.hint}</p>}
            </div>
          </li>
        );
      })}
    </ol>
  );
}
