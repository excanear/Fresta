import type { AppError, Inventory, Settings } from "./api";

export type LinkState = "ready" | "attention" | "checking" | "unavailable";

export interface ChainLink {
  name: string;
  state: LinkState;
  detail: string;
}

export interface InferenceState {
  settings: Settings | null;
  inventory: Inventory | null;
  error: AppError | null;
  checking: boolean;
}

/** What the AI link can truthfully claim. "Ready" requires a model that passed the check just now. */
export function inferenceLink({ settings, inventory, error, checking }: InferenceState): ChainLink {
  const link = (state: LinkState, detail: string): ChainLink => ({ name: "Modelo de IA", state, detail });
  if (checking) return link("checking", "Verificando o Ollama…");
  if (error) return link("attention", error.message);
  if (!settings || !inventory) return link("checking", "Lendo as preferências…");
  if (!settings.model) {
    return link("attention", inventory.models.some((item) => item.usable) ? "Escolha o modelo que o Strix vai usar." : "Nenhum modelo instalado consegue executar o Strix.");
  }
  const chosen = inventory.models.find((item) => item.model.name === settings.model);
  if (!chosen) return link("attention", `O modelo ${settings.model} não está mais instalado.`);
  if (!chosen.usable) return link("attention", `O modelo ${settings.model} não consegue executar o Strix.`);
  return link("ready", `${settings.model}, ${settings.isThisComputer ? "neste computador" : "em outra máquina"}.`);
}
