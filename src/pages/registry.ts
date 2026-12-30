export const pages = [
  { id: "dashboard", name: "Dashboard" },
  { id: "scans", name: "Avaliações" },
  { id: "findings", name: "Vulnerabilidades" },
  { id: "reports", name: "Relatórios" },
  { id: "models", name: "Modelos de IA" },
  { id: "system", name: "Sistema" },
  { id: "settings", name: "Configurações" },
] as const;

/** The assistant opens from other pages, so it stays out of the menu. */
export type PageId = (typeof pages)[number]["id"] | "setup";
