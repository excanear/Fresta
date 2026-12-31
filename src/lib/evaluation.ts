import type { Evaluation, Live, Mode } from "./api";
import type { LinkState } from "./chain";

export const modeText: Record<Mode, { name: string; detail: string }> = {
  quick: { name: "Rápida", detail: "Procura as falhas mais prováveis e de maior impacto." },
  standard: { name: "Padrão", detail: "Equilibra cobertura e tempo." },
  deep: { name: "Profunda", detail: "Explora o alvo com vários agentes. Pode levar muitas horas em IA local." },
};

export const phaseText: Record<Live["phase"], string> = {
  loading_model: "Abrindo o modelo de IA. Pode levar alguns minutos…",
  connecting: "Ligando o Ubuntu à IA…",
  copying: "Copiando a pasta…",
  running: "Em andamento",
  stopping: "Parando e salvando o progresso…",
};

export const stateText: Record<Evaluation["state"], { name: string; mark: LinkState }> = {
  running: { name: "Em andamento", mark: "checking" },
  completed: { name: "Concluída", mark: "ready" },
  stopped: { name: "Parada por você", mark: "unavailable" },
  interrupted: { name: "Interrompida", mark: "attention" },
  failed: { name: "Não concluída", mark: "attention" },
};

/** Says who or what stopped it, because not every stop comes from the person. */
export function stateName(item: Pick<Evaluation, "state" | "outOfBudget" | "outOfRequests" | "outOfMemory">): string {
  if (item.state === "stopped") {
    if (item.outOfBudget) return "Parada no limite de gasto";
    if (item.outOfRequests) return "Parada no limite de pedidos";
    if (item.outOfMemory) return "Parada por falta de memória";
  }
  return stateText[item.state].name;
}

const severities = ["critical", "high", "medium", "low", "info"];
const severityNames: Record<string, string> = { critical: "Crítica", high: "Alta", medium: "Média", low: "Baixa", info: "Informativa", none: "Sem impacto" };

export const severityText = (severity: string) => severityNames[severity.toLowerCase()] ?? "Não classificada";

/** Most severe first. An unknown severity comes before everything, so it is never overlooked. */
export function bySeverity<T extends { severity: string }>(findings: T[]): T[] {
  const rank = ({ severity }: T) => (severity.toLowerCase() === "none" ? severities.length : severities.indexOf(severity.toLowerCase()));
  return [...findings].sort((a, b) => rank(a) - rank(b));
}

/** An empty result is never presented as proof of safety. */
export function resultText({ state, findings }: Pick<Evaluation, "state" | "findings">): string {
  const count = findings.length;
  if (count > 0) return count === 1 ? "1 falha registrada" : `${count} falhas registradas`;
  if (state === "running") return "Nenhuma falha registrada até agora";
  if (state === "completed") return "Nenhuma falha registrada. Isso não prova que o alvo é seguro.";
  return "Nenhuma falha registrada antes do fim. O alvo não foi avaliado por completo.";
}

const outcomes: Record<string, string> = {
  reported: "Falha registrada",
  no_issue_found: "Testado, nada encontrado",
  ruled_out: "Suspeita descartada",
  not_applicable: "Não se aplica",
  needs_follow_up: "Precisa de mais investigação",
};

export const outcomeText = (outcome: string) => outcomes[outcome] ?? outcome;

const efforts: Record<string, string> = { low: "Baixo", medium: "Médio", high: "Alto" };
const confidences: Record<string, string> = { low: "Baixa", medium: "Média", high: "Alta" };

export const effortText = (level: string) => efforts[level.toLowerCase()] ?? level;
export const confidenceText = (level: string) => confidences[level.toLowerCase()] ?? level;

const tools: Record<string, string> = {
  exec_command: "Executou um comando",
  write_stdin: "Interagiu com um comando",
  create_vulnerability_report: "Registrou uma falha",
  update_vulnerability_report: "Atualizou uma falha",
  delete_vulnerability_report: "Retirou uma falha",
  create_agent: "Criou um agente",
  finish_scan: "Concluiu a avaliação",
  agent_finish: "Concluiu sua parte",
  think: "Planejou o próximo passo",
  load_skill: "Consultou um guia de teste",
  web_search: "Pesquisou na web",
};

export const toolText = (tool: string) => tools[tool] ?? `Usou a ferramenta ${tool}`;

const dateTime = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "short" });
const time = new Intl.DateTimeFormat("pt-BR", { timeStyle: "medium" });

function show(format: Intl.DateTimeFormat, text: string): string {
  const date = new Date(text);
  return Number.isNaN(date.getTime()) ? "" : format.format(date);
}

export const showDate = (text: string) => show(dateTime, text);
export const showTime = (text: string) => show(time, text);
