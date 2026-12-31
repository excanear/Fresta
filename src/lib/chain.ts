import type { AppError, Check, Hosted, Inventory, Settings } from "./api";

export type LinkState = "ready" | "attention" | "checking" | "unavailable";
export type LinkAction = NonNullable<Check["action"]> | "configure_model";

export interface ChainLink {
  name: string;
  state: LinkState;
  detail: string;
  hint: string | null;
  action: LinkAction | null;
}

/** One component as the interface knows it. `busy` replaces the last result, so nothing stale looks current. */
export interface Part {
  check: Check | null;
  busy: string | null;
  error: AppError | null;
}

export interface InferenceState {
  settings: Settings | null;
  inventory: Inventory | null;
  error: AppError | null;
  checking: boolean;
}

export interface ExternalState {
  /** `null` until Windows answers. */
  hasKey: boolean | null;
  hosted: Hosted | null;
  error: AppError | null;
  checking: boolean;
}

export function partLink(name: string, { check, busy, error }: Part): ChainLink {
  if (busy) return { name, state: "checking", detail: busy, hint: null, action: null };
  // A failed start keeps the button, so the user can try again.
  if (error) return { name, state: "attention", detail: error.message, hint: error.hint, action: check?.action ?? null };
  if (!check) return { name, state: "checking", detail: "Aguardando a verificação…", hint: null, action: null };
  return { name, ...check, state: check.state === "blocked" ? "unavailable" : check.state };
}

/** "Ready" requires a model that passed the check just now and a path from Ubuntu to it. */
export function aiLink({ settings, inventory, error, checking }: InferenceState, path: Part): ChainLink {
  const name = "Modelo de IA";
  const link = (state: LinkState, detail: string, hint: string | null = null): ChainLink => ({ name, state, detail, hint, action: state === "attention" ? "configure_model" : null });
  if (path.busy) return partLink(name, path);
  if (checking) return link("checking", "Verificando o Ollama…");
  if (error) {
    const start = path.check?.action ?? null;
    const shown = path.error ?? error;
    return { ...link("attention", shown.message, shown.hint), action: start ?? "configure_model" };
  }
  if (!settings || !inventory) return link("checking", "Lendo as preferências…");
  if (!settings.model) {
    return link("attention", inventory.models.some((item) => item.usable) ? "Escolha o modelo que o Strix vai usar." : "Nenhum modelo instalado consegue executar o Strix.");
  }
  const chosen = inventory.models.find((item) => item.model.name === settings.model);
  if (!chosen) return link("attention", `O modelo ${settings.model} não está mais instalado.`);
  if (!chosen.usable) return link("attention", `O modelo ${settings.model} não consegue executar o Strix.`);
  const reach = partLink(name, path);
  if (reach.state !== "ready") return reach;
  return link("ready", `${settings.model}, ${settings.isThisComputer ? "neste computador" : "em outra máquina"}.`, reach.hint);
}

/** "Ready" requires a key and a model that OpenRouter accepted just now, and a path from Ubuntu to it. */
export function externalLink(settings: Settings, { hasKey, hosted, error, checking }: ExternalState, path: Part): ChainLink {
  const name = "Modelo de IA";
  const link = (state: LinkState, detail: string, hint: string | null = null): ChainLink => ({ name, state, detail, hint, action: state === "attention" ? "configure_model" : null });
  if (checking) return link("checking", "Verificando o OpenRouter…");
  if (error) return link("attention", error.message, error.hint);
  if (hasKey === null) return link("checking", "Procurando a chave…");
  if (!hasKey) return link("attention", "Falta a chave do OpenRouter.");
  if (!hosted) return link("checking", "Verificando o OpenRouter…");
  if (!settings.externalModel) return link("attention", "Escolha o modelo que o Strix vai usar.");
  const model = hosted.models.find(({ id }) => id === settings.externalModel);
  if (model?.free && hosted.freeRequests?.remaining === 0) return link("attention", "Os pedidos gratuitos de hoje acabaram. O OpenRouter libera mais às 21h, no horário de Brasília.");
  if (!model) return link("attention", `O modelo ${settings.externalModel} não está mais disponível.`);
  const reach = partLink(name, path);
  if (reach.state !== "ready") return reach;
  return link("ready", `${settings.externalModel}, pelo OpenRouter.`);
}
