import { type FormEvent, useEffect, useState } from "react";
import { Button, ErrorNote, Page } from "../components/ui";
import { type AppError, type Assessment, toAppError } from "../lib/api";
import { contextSize, gigabytes, parameterCount } from "../lib/format";
import type { Environment } from "../lib/useEnvironment";

const thisComputer = "http://127.0.0.1:11434";

export function Models({ environment }: { environment: Environment }) {
  const { settings, inventory, error, addressError, checking, selectModel } = environment.inference;
  return (
    <Page title="Modelos de IA" intro="A IA roda no Ollama, neste computador ou em outra máquina sua. O aplicativo não usa provedores externos.">
      <section>
        <h2>Onde a IA roda</h2>
        {settings ? <MachineForm key={settings.endpoint} endpoint={settings.endpoint} local={settings.isThisComputer} busy={environment.verifying} submit={environment.setMachine} /> : !error && <p className="mt-4 text-mist">Lendo as preferências…</p>}
        <div className="mt-5" aria-live="polite">
          {addressError && <div className="mb-4"><ErrorNote error={addressError} /></div>}
          {checking && settings && <p className="text-mist">Procurando o Ollama em {settings.endpoint}…</p>}
          {!checking && error && <ErrorNote error={error} />}
          {!checking && !error && inventory && <p>Conectado ao Ollama {inventory.version}.</p>}
        </div>
      </section>
      {inventory && !checking && !error && <ModelList models={inventory.models} chosen={settings?.model ?? null} select={selectModel} />}
    </Page>
  );
}

function MachineForm({ endpoint, local, busy, submit }: { endpoint: string; local: boolean; busy: boolean; submit: (address?: string) => Promise<void> }) {
  const [here, setHere] = useState(local);
  const [address, setAddress] = useState(local ? "" : endpoint);
  // A custom local port must survive a new check.
  const localAddress = local ? endpoint : thisComputer;
  const send = (event: FormEvent) => {
    event.preventDefault();
    void submit(here ? localAddress : address);
  };
  const choice = "flex cursor-pointer items-center gap-3 py-1.5";
  return (
    <form onSubmit={send} className="mt-4">
      <fieldset disabled={busy}>
        <legend className="sr-only">Máquina com o Ollama</legend>
        <label className={choice}><input type="radio" name="machine" className="size-4 accent-bone" checked={here} onChange={() => setHere(true)} />Neste computador</label>
        <label className={choice}><input type="radio" name="machine" className="size-4 accent-bone" checked={!here} onChange={() => setHere(false)} />Em outra máquina da minha rede</label>
        {!here && (
          <div className="mt-3 max-w-md pl-7">
            <label htmlFor="address" className="block font-medium">Nome ou IP da máquina</label>
            <input id="address" required value={address} onChange={(event) => setAddress(event.target.value)} spellCheck={false} autoComplete="off" aria-describedby="address-help" className="mt-1.5 h-10 w-full rounded-md border border-line bg-perch px-3" />
            <p id="address-help" className="mt-2 text-mist">Exemplo: 192.168.0.20. A porta padrão é 11434. Com http, os dados da avaliação trafegam sem criptografia, então use só redes em que você confia.</p>
          </div>
        )}
        <Button type="submit" primary className="mt-4" disabled={busy}>Salvar e verificar</Button>
      </fieldset>
    </form>
  );
}

function ModelList({ models, chosen, select }: { models: Assessment[]; chosen: string | null; select: (name: string) => Promise<void> }) {
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => setError(null), [models]);
  const choose = async (name: string) => {
    setPending(name);
    setError(null);
    try {
      await select(name);
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setPending(null);
    }
  };
  return (
    <section>
      <h2>Modelos instalados</h2>
      {models.length === 0 && <p className="mt-3 max-w-[65ch] text-mist">Este Ollama não tem modelos. O Strix precisa de um modelo que use ferramentas e aceite pelo menos 96 mil tokens de contexto.</p>}
      {error && <div className="mt-4"><ErrorNote error={error} /></div>}
      <ul className="mt-3 divide-y divide-line">
        {models.map(({ model, usable, blockers, warnings }) => (
          <li key={model.name} className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3 py-5">
            <div className="min-w-0 flex-1 basis-80">
              <h3 className="break-words font-semibold">{model.name}</h3>
              <p className="mt-1 text-mist">Contexto: {contextSize(model.contextTokens)}. Parâmetros: {parameterCount(model.parameters)}. Tamanho: {gigabytes(model.sizeBytes)}.</p>
              {(usable ? warnings : blockers).map((text) => <p key={text} className="mt-2 max-w-[65ch]">{text}</p>)}
            </div>
            {!usable ? <p className="font-medium text-amber">Não serve para o Strix</p>
              : model.name === chosen ? <p className="font-medium text-sage">Em uso</p>
              : <Button disabled={pending !== null} onClick={() => void choose(model.name)}>{pending === model.name ? "Conferindo…" : "Usar este modelo"}</Button>}
          </li>
        ))}
      </ul>
    </section>
  );
}
