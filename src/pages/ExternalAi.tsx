import { type FormEvent, useState } from "react";
import { Button, ErrorNote } from "../components/ui";
import { type AppError, type Hosted, type HostedModel, type Settings, api, toAppError } from "../lib/api";
import { contextSize, dollars } from "../lib/format";
import type { Environment } from "../lib/useEnvironment";

const field = "mt-1.5 h-10 w-full rounded-md border border-line bg-perch px-3";

/** Everything about OpenRouter: consent, key, model and spending limit. */
export function ExternalAi({ environment, settings, evaluating }: { environment: Environment; settings: Settings; evaluating: boolean }) {
  const { external, inference, verifyAiAgain } = environment;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  const attempt = async (work: () => Promise<unknown>) => {
    setBusy(true);
    setError(null);
    try {
      await work();
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setBusy(false);
    }
  };
  const select = async (id: string, accepts = false) => {
    inference.setSettings(await api.selectExternalModel(id, accepts));
    void verifyAiAgain();
  };
  const saveKey = async (key: string) => {
    const { models } = await external.saveKey(key);
    const suggested = models.find((model) => model.recommended);
    if (!settings.externalModel && suggested) await select(suggested.id);
    else void verifyAiAgain();
  };
  return (
    <>
      <section>
        <h2>Chave do OpenRouter</h2>
        {external.hasKey ? (
          <div className="mt-3">
            <p>Chave salva no Gerenciador de Credenciais do Windows.{external.hosted?.remainingUsd != null && ` Ela ainda pode gastar ${dollars(external.hosted.remainingUsd)}.`}</p>
            <Button className="mt-4" disabled={busy || evaluating} onClick={() => void attempt(external.removeKey)}>Remover chave</Button>
          </div>
        ) : external.hasKey === false ? <KeyForm busy={busy} save={(key) => attempt(() => saveKey(key))} /> : <p className="mt-3 text-mist">Procurando a chave…</p>}
        <div className="mt-5" aria-live="polite">
          {error && <ErrorNote error={error} />}
          {!error && external.error && <ErrorNote error={external.error} />}
          {external.checking && external.hasKey && <p className="text-mist">Consultando o OpenRouter…</p>}
        </div>
      </section>
      {external.hosted && <ModelChoice hosted={external.hosted} chosen={settings.externalModel} acceptsFree={settings.acceptsFree} busy={busy} select={(id, accepts) => void attempt(() => select(id, accepts))} />}
      {!external.hosted?.models.find((model) => model.id === settings.externalModel)?.free && <Budget key={settings.budgetUsd} value={settings.budgetUsd} busy={busy} save={(value) => void attempt(async () => inference.setSettings(await api.setBudget(value)))} />}
    </>
  );
}

function KeyForm({ busy, save }: { busy: boolean; save: (key: string) => Promise<void> }) {
  const [key, setKey] = useState("");
  const send = async (event: FormEvent) => {
    event.preventDefault();
    await save(key);
    setKey("");
  };
  return (
    <form onSubmit={(event) => void send(event)} className="mt-3 max-w-md">
      <label htmlFor="external-key" className="block font-medium">Sua chave</label>
      <input id="external-key" type="password" required value={key} onChange={(event) => setKey(event.target.value)} spellCheck={false} autoComplete="off" aria-describedby="external-key-help" className={field} />
      <p id="external-key-help" className="mt-2 text-mist">Crie uma em openrouter.ai, em Keys. Os modelos pagos exigem créditos na conta e são cobrados de você pelo OpenRouter. Lá também dá para limitar quanto a chave pode gastar. Os gratuitos não exigem créditos.</p>
      <Button type="submit" primary className="mt-4" disabled={busy || !key.trim()}>{busy ? "Verificando…" : "Verificar e salvar"}</Button>
    </form>
  );
}

const label = (model: HostedModel) => model.free ? model.name || model.id : `${model.name || model.id} (${dollars(model.inputPrice)} / ${dollars(model.outputPrice)})`;

function ModelChoice({ hosted: { models, freeRequests }, chosen, acceptsFree, busy, select }: { hosted: Hosted; chosen: string | null; acceptsFree: boolean; busy: boolean; select: (id: string, accepts: boolean) => void }) {
  // A free model waits here until the person accepts what it does with the data.
  const [waiting, setWaiting] = useState<string | null>(null);
  const pending = acceptsFree ? null : waiting;
  const pick = (id: string) => {
    const asks = !acceptsFree && models.some((model) => model.id === id && model.free);
    setWaiting(asks ? id : null);
    if (!asks) select(id, false);
  };
  const current = models.find((model) => model.id === chosen);
  const groups: [string, HostedModel[]][] = [
    ["Recomendado pelo Strix", models.filter((model) => model.recommended)],
    ["Gratuitos, com limite por dia", models.filter((model) => model.free && !model.warning)],
    ["Outros", models.filter((model) => !model.recommended && !model.free && !model.warning)],
    ["Costumam recusar testes de segurança", models.filter((model) => !model.recommended && model.warning)],
  ];
  return (
    <section>
      <h2>Modelo</h2>
      <div className="mt-3 max-w-xl">
        <label htmlFor="external-model" className="block font-medium">Modelo que o Strix vai usar</label>
        <select id="external-model" value={pending ?? current?.id ?? ""} disabled={busy} onChange={(event) => pick(event.target.value)} aria-describedby="external-model-help" className={field}>
          {!current && !pending && <option value="" disabled>Escolha um modelo</option>}
          {groups.map(([name, items]) => items.length > 0 && (
            <optgroup key={name} label={name}>
              {items.map((model) => <option key={model.id} value={model.id}>{label(model)}</option>)}
            </optgroup>
          ))}
        </select>
        <p id="external-model-help" className="mt-2 text-mist">Entre parênteses, o preço por milhão de tokens lidos e escritos. Só aparecem modelos que conseguem executar o Strix.</p>
        {chosen && !current && <p className="mt-2">O modelo {chosen} não está mais disponível.</p>}
        {pending && (
          <div className="mt-4 border-l-4 border-amber bg-perch px-4 py-3">
            <p>Modelos gratuitos podem guardar e usar para treino o que o Strix enviar. Use só com código público ou de teste, nunca com senhas, dados de clientes ou código privado.</p>
            <p className="mt-2">O OpenRouter limita os pedidos por dia, e uma avaliação usa muitos. Se eles acabarem, ela para e pode ser retomada depois.</p>
            <Button primary className="mt-4" disabled={busy} onClick={() => select(pending, true)}>Entendi, usar o gratuito</Button>
          </div>
        )}
        {!pending && current?.free && <p className="mt-2">Os dados enviados podem ser usados para treino.{freeRequests && ` Restam ${freeRequests.remaining} de ${freeRequests.limit} pedidos gratuitos hoje.`}</p>}
        {!pending && current && <p className="mt-2 text-mist">Contexto: {contextSize(current.contextTokens)}.</p>}
        {!pending && current?.warning && <p className="mt-2">{current.warning}</p>}
      </div>
    </section>
  );
}

function Budget({ value, busy, save }: { value: number; busy: boolean; save: (value: number) => void }) {
  const [text, setText] = useState(String(value));
  const send = (event: FormEvent) => {
    event.preventDefault();
    save(Number(text));
  };
  return (
    <section>
      <h2>Limite de gasto</h2>
      <form onSubmit={send} className="mt-3">
        <label htmlFor="budget" className="block font-medium">Máximo por avaliação, em dólares</label>
        <div className="mt-1.5 flex gap-3">
          <input id="budget" type="number" required min={1} max={1000} step={1} value={text} onChange={(event) => setText(event.target.value)} aria-describedby="budget-help" className="h-10 w-28 rounded-md border border-line bg-perch px-3 tabular-nums" />
          <Button type="submit" disabled={busy || text === String(value)}>Salvar</Button>
        </div>
        <p id="budget-help" className="mt-2 max-w-[65ch] text-mist">Ao chegar no limite, o Strix para e salva o progresso. O gasto pode passar um pouco, porque os pedidos já enviados terminam. Retomar libera mais uma vez este valor.</p>
      </form>
    </section>
  );
}
