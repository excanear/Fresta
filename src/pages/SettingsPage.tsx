import { useEffect, useRef, useState } from "react";
import { Button, ErrorNote, Facts, Page } from "../components/ui";
import { type AppError, api, toAppError } from "../lib/api";
import type { Environment } from "../lib/useEnvironment";

export function SettingsPage({ environment }: { environment: Environment }) {
  const { settings } = environment;
  const [error, setError] = useState<AppError | null>(null);
  const change = async (enabled: boolean) => {
    setError(null);
    try {
      await environment.setAutoStart(enabled);
    } catch (reason) {
      setError(toAppError(reason));
    }
  };
  return (
    <Page title="Configurações">
      <section>
        <h2>Ao abrir o aplicativo</h2>
        <label className="mt-4 flex cursor-pointer items-start gap-3">
          <input type="checkbox" className="mt-1 size-4 accent-bone" disabled={!settings} checked={settings?.autoStart ?? false} onChange={(event) => void change(event.target.checked)} aria-describedby="auto-start-help" />
          {settings?.provider === "openrouter" ? "Iniciar o Docker" : "Iniciar o Docker e o Ollama deste computador"}
        </label>
        <p id="auto-start-help" className="mt-1 max-w-[65ch] pl-7 text-mist">Só inicia o que estiver parado. Desligue para economizar memória quando não for usar o Strix.</p>
        {error && <div className="mt-4"><ErrorNote error={error} /></div>}
      </section>
      <Uninstall />
      <section>
        <h2>Sobre</h2>
        <Facts items={[["Versão", __APP_VERSION__], ["Preferências salvas em", settings?.file ?? "não lido"]]} />
        <p className="mt-4 max-w-[65ch] text-mist">Projeto independente, sem vínculo com os criadores do Strix, a Docker, a Ollama ou o OpenRouter. A licença do aplicativo está em LICENSE.txt, e as das bibliotecas usadas em LICENCAS-DE-TERCEIROS.txt, na pasta do aplicativo.</p>
      </section>
    </Page>
  );
}

function Uninstall() {
  const [name, setName] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  const [removed, setRemoved] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => { api.createdEnvironment().then(setName, () => setName(null)); }, []);
  const remove = async () => {
    setAsking(false);
    setBusy(true);
    setError(null);
    try {
      await api.removeEnvironment();
      setName(null);
      setRemoved(true);
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section>
      <h2>Desinstalar</h2>
      <p className="mt-2 max-w-[65ch] text-mist">Remova o Fresta Intelligence em Aplicativos, nas Configurações do Windows. Docker Desktop e Ollama aparecem na mesma lista e continuam instalados, porque outros programas podem usá-los. Se você salvou uma chave do OpenRouter, remova-a antes em Modelos de IA.</p>
      {name && (
        <>
          <p className="mt-3 max-w-[65ch]">O aplicativo criou o {name}, onde ficam o Strix e todos os resultados. O Windows não o remove junto com o aplicativo, então apague-o aqui antes de desinstalar.</p>
          <Button className="mt-4" disabled={busy} onClick={() => setAsking(true)}>{busy ? "Apagando…" : `Apagar o ${name}`}</Button>
        </>
      )}
      <p role="status" className="mt-3">{removed && "O Ubuntu e os resultados foram apagados."}</p>
      {error && <ErrorNote error={error} />}
      {asking && name && <RemoveDialog name={name} close={() => setAsking(false)} confirm={() => void remove()} />}
    </section>
  );
}

function RemoveDialog({ name, close, confirm }: { name: string; close: () => void; confirm: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current?.showModal(), []);
  return (
    <dialog ref={dialog} aria-labelledby="environment-title" onCancel={(event) => { event.preventDefault(); close(); }} className="m-auto max-w-md rounded-lg border border-line bg-perch p-6 text-bone backdrop:bg-night/80">
      <h2 id="environment-title">Apagar o {name}?</h2>
      <p className="mt-2 text-mist">Todos os resultados, relatórios e qualquer outro arquivo guardado nele serão apagados. Não dá para desfazer. Copie antes o que quiser manter.</p>
      <div className="mt-5 flex flex-wrap justify-end gap-3">
        <Button autoFocus onClick={close}>Manter</Button>
        <Button primary onClick={confirm}>Apagar tudo</Button>
      </div>
    </dialog>
  );
}
