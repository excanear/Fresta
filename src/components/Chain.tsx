import type { ChainLink, LinkAction } from "../lib/chain";
import type { Environment } from "../lib/useEnvironment";
import type { PageId } from "../pages/registry";
import { Button, StateMark } from "./ui";

const labels: Record<LinkAction, string> = {
  start_docker: "Iniciar o Docker",
  start_ollama: "Iniciar o Ollama",
  configure_model: "Configurar modelo",
  install: "Instalar o que falta",
};

/** The components Strix needs, in the order they depend on each other. */
export function Chain({ environment, open }: { environment: Environment; open: (page: PageId) => void }) {
  const { chain, verifying, act } = environment;
  const run = (action: LinkAction) => (action === "configure_model" ? open("models") : action === "install" ? open("setup") : act(action));
  return (
    <ol>
      {chain.map((link, index) => (
        <li key={link.name} className="relative flex gap-4 pb-8 last:pb-0">
          {index < chain.length - 1 && <span aria-hidden className={`absolute bottom-0 left-3 top-6 -translate-x-1/2 border-l-2 ${link.state === "ready" ? "border-sage" : "border-dashed border-line"}`} />}
          <StateMark state={link.state} />
          <LinkText link={link} disabled={verifying} run={run} />
        </li>
      ))}
    </ol>
  );
}

function LinkText({ link, disabled, run }: { link: ChainLink; disabled: boolean; run: (action: LinkAction) => void }) {
  const { action } = link;
  return (
    <div className="min-w-0 flex-1">
      <h2 className="leading-6">{link.name}</h2>
      <div aria-live="polite" className="max-w-[65ch]">
        <p className={`mt-1 ${link.state === "unavailable" || link.state === "checking" ? "text-mist" : ""}`}>{link.detail}</p>
        {link.hint && <p className="mt-1 text-mist">{link.hint}</p>}
      </div>
      {action && <Button primary className="mt-4" disabled={disabled && action !== "configure_model"} onClick={() => run(action)}>{labels[action]}</Button>}
    </div>
  );
}
