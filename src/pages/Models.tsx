import { type FormEvent, useState } from "react";
import { Button, ErrorNote, Page } from "../components/ui";
import { ModelList } from "./ModelList";
import { ModelDownload } from "./ModelDownload";
import type { Downloads } from "../lib/useDownload";
import type { Environment } from "../lib/useEnvironment";

const thisComputer = "http://127.0.0.1:11434";

export function Models({ environment, downloads, evaluating }: { environment: Environment; downloads: Downloads; evaluating: boolean }) {
  const { settings, inventory, error, addressError, checking, selectModel, removeModel } = environment.inference;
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
      {inventory && !checking && !error && <ModelList models={inventory.models} chosen={settings?.model ?? null} evaluating={evaluating} select={selectModel} remove={removeModel} />}
      {settings && inventory && !error && <ModelDownload downloads={downloads} installed={inventory.models.map(({ model }) => model.name)} here={settings.isThisComputer} />}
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
