export const pages = [
  { id: "dashboard", name: "Dashboard" },
  { id: "scans", name: "Avaliações" },
  { id: "findings", name: "Vulnerabilidades" },
  { id: "reports", name: "Relatórios" },
  { id: "models", name: "Modelos de IA" },
  { id: "system", name: "Sistema" },
  { id: "settings", name: "Configurações" },
] as const;

export type PageId = (typeof pages)[number]["id"];

/** Sections that exist in the plan but have nothing behind them yet. */
export const upcoming: Partial<Record<PageId, string>> = {
  scans: "Aqui você vai criar avaliações, acompanhar o agente e consultar o histórico.",
  findings: "Aqui vão aparecer as falhas encontradas, com evidências e correções.",
  reports: "Aqui você vai ler e exportar os relatórios de cada avaliação.",
};
