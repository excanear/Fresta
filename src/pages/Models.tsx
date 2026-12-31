import { type FormEvent, useState } from "react";
import { Button, ErrorNote, Page } from "../components/ui";
import { ExternalAi } from "./ExternalAi";
import { ModelList } from "./ModelList";
import { ModelDownload } from "./ModelDownload";
import { type AppError, type Provider, type Settings, toAppError } from "../lib/api";
import type { Downloads } from "../lib/useDownload";
import type { Environment } from "../lib/useEnvironment";

const thisComputer = "http://127.0.0.1:11434";

export function Models({ environment, downloads, evaluating }: { environment: Environment; downloads: Downloads; evaluating: boolean }) {
  const { settings, inventory, error, addressError, checking, selectModel, removeModel } = environment.inference;
  return (
    <Page title="Modelos de IA" intro="O Strix usa uma IA para planejar e executar os testes. Escolha se ela roda nas suas máquinas ou em um serviço externo.">
      {settings && <ProviderChoice key={settings.provider} settings={settings} busy={environment.verifying || evaluating} choose={environment.chooseProvider} />}
      {settings?.provider === "openrouter" ? <ExternalAi environment={environment} settings={settings} evaluating={evaluating} /> : <>
      <section>
        <h2>Máquina com o Ollama</h2>
        {settings ? <MachineForm key={settings.endpoint} endpoint={settings.endpoint} local={settings.isThisComputer} busy={environment.verifying} submit={environment.setMachine} /> : !error && <p className="mt-4 text-mist">Lendo as preferências…</p>}
        <div className="mt-5" aria-live="polite">
          {addressError && <div className="mb-4"><ErrorNote error={addressError} /></div>}
          {checking && settings && <p className="text-mist">Procurando o Ollama em {settings.endpoint}…</p>}
          {!checking && error && <ErrorNote error={error} />}
          {!checking && !error && inventory && <p>Conectado ao Ollama {inventory.version}.</p>}
        </div>
      </section>
      {inventory && !checking && !error && <ModelList models={inventory.models} chosen={settings?.model ?? null} evaluating={evaluating} select={selectModel} remove={removeModel} />}
      {settings && inventory && !error && <ModelDownload downloads={downloads} installed={inventory.models.map(({ model }) => model.name)} here={settings.isThisComputer} />}
      </>}
    </Page>
  );
}

const choice = "flex cursor-pointer items-start gap-3 py-1.5";

function ProviderChoice({ settings, busy, choose }: { settings: Settings; busy: boolean; choose: (provider: Provider, accepts: boolean) => Promise<void> }) {
  const [wanted, setWanted] = useState<Provider>(settings.provider);
  const [accepted, setAccepted] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  const needsConsent = wanted === "openrouter" && !settings.acceptsExternal;
  const send = async (event: FormEvent) => {
    event.preventDefault();
    setError(null);
    try {
      await choose(wanted, accepted);
    } catch (reason) {
      setError(toAppError(reason));
    }
  };
  return (
    <section>
      <h2>Onde a IA roda</h2>
      <form onSubmit={(event) => void send(event)} className="mt-4">
        <fieldset disabled={busy}>
          <legend className="sr-only">Onde a IA roda</legend>
          <label className={choice}><input type="radio" name="provider" className="mt-1 size-4 accent-bone" checked={wanted === "ollama"} onChange={() => setWanted("ollama")} /><span>Nas minhas máquinas, com o Ollama<span className="block text-mist">Os dados não vão para um serviço externo. Exige um computador forte.</span></span></label>
          <label className={choice}><input type="radio" name="provider" className="mt-1 size-4 accent-bone" checked={wanted === "openrouter"} onChange={() => setWanted("openrouter")} /><span>IA externa, pelo OpenRouter<span className="block text-mist">Funciona em computadores comuns. Exige uma chave sua. Há modelos pagos e gratuitos.</span></span></label>
          {needsConsent && (
            <div className="mt-4 max-w-[70ch] border-l-4 border-amber bg-perch px-4 py-3">
              <p>Com a IA externa, o que o Strix lê sai deste computador: código, respostas do site, senhas ou dados pessoais que ele encontrar e as falhas. Isso passa pelo OpenRouter e pela empresa que roda o modelo, que pode ficar em outro país. Nos modelos pagos, o aplicativo pede só empresas que não usam os dados para treino, mas não tem como conferir. Os gratuitos têm um aviso próprio.</p>
              <label className="mt-3 flex cursor-pointer items-start gap-3 font-medium"><input type="checkbox" className="mt-1 size-4 shrink-0 accent-bone" checked={accepted} onChange={(event) => setAccepted(event.target.checked)} />Entendi e posso enviar os dados dos alvos que eu avaliar.</label>
            </div>
          )}
          {wanted !== settings.provider && <Button type="submit" primary className="mt-4" disabled={busy || (needsConsent && !accepted)}>Usar esta opção</Button>}
        </fieldset>
      </form>
      {error && <div className="mt-4"><ErrorNote error={error} /></div>}
    </section>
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
  return (
    <form onSubmit={send} className="mt-4">
      <fieldset disabled={busy}>
        <legend className="sr-only">Máquina com o Ollama</legend>
        <label className={choice}><input type="radio" name="machine" className="mt-1 size-4 accent-bone" checked={here} onChange={() => setHere(true)} />Neste computador</label>
        <label className={choice}><input type="radio" name="machine" className="mt-1 size-4 accent-bone" checked={!here} onChange={() => setHere(false)} />Em outra máquina da minha rede</label>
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
