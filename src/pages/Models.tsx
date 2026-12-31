import { Page } from "../components/ui";
import type { Environment } from "../lib/useEnvironment";
import { ExternalAi } from "./ExternalAi";

export function Models({ environment }: { environment: Environment }) {
  const { settings } = environment;
  return (
    <Page title="Modelos de IA" intro="O Strix usa uma IA externa, pelo OpenRouter, para planejar e executar os testes. Configure a chave e o modelo aqui.">
      {settings ? <ExternalAi environment={environment} settings={settings} /> : <p className="mt-4 text-mist">Lendo as preferências…</p>}
    </Page>
  );
}
