import { Button, Page, StateMark } from "../components/ui";
import { type ChainLink, inferenceLink } from "../lib/chain";
import type { Inference } from "../lib/useInference";
import type { PageId } from "./registry";

const notDetected = "Esta versão ainda não verifica este componente.";

export function Dashboard({ inference, open }: { inference: Inference; open: (page: PageId) => void }) {
  const ai = inferenceLink(inference);
  const chain: ChainLink[] = [
    { name: "Ubuntu no WSL", state: "unavailable", detail: notDetected },
    { name: "Docker", state: "unavailable", detail: notDetected },
    { name: "Strix", state: "unavailable", detail: notDetected },
    ai,
  ];
  return (
    <Page title="Ainda não é possível iniciar avaliações" intro="O Strix só funciona com todos estes componentes prontos, nesta ordem. Por enquanto, o aplicativo verifica apenas o modelo de IA.">
      <section aria-label="Componentes necessários">
        <ol>
          {chain.map((link, index) => (
            <li key={link.name} className="relative flex gap-4 pb-8 last:pb-0">
              {index < chain.length - 1 && <span aria-hidden className={`absolute bottom-0 left-3 top-6 -translate-x-1/2 border-l-2 border-line ${link.state === "ready" ? "" : "border-dashed"}`} />}
              <StateMark state={link.state} />
              <div className="min-w-0 flex-1">
                <h2 className="leading-6">{link.name}</h2>
                <p className={`mt-1 max-w-[60ch] ${link.state === "unavailable" ? "text-mist" : ""}`} aria-live={link === ai ? "polite" : undefined}>{link.detail}</p>
                {link === ai && ai.state === "attention" && (
                  <Button primary className="mt-4" onClick={() => open("models")}>Configurar modelo</Button>
                )}
              </div>
            </li>
          ))}
        </ol>
      </section>
    </Page>
  );
}
