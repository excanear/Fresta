import { useState } from "react";
import { ErrorNote, Facts, Page } from "../components/ui";
import { type AppError, toAppError } from "../lib/api";
import type { Environment } from "../lib/useEnvironment";

export function SettingsPage({ environment }: { environment: Environment }) {
  const { settings } = environment.inference;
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
          Iniciar o Docker e o Ollama deste computador
        </label>
        <p id="auto-start-help" className="mt-1 max-w-[65ch] pl-7 text-mist">Só inicia o que estiver parado. Desligue para economizar memória quando não for usar o Strix.</p>
        {error && <div className="mt-4"><ErrorNote error={error} /></div>}
      </section>
      <section>
        <h2>Sobre</h2>
        <Facts items={[["Versão", __APP_VERSION__], ["Preferências salvas em", settings?.file ?? "não lido"]]} />
      </section>
    </Page>
  );
}
