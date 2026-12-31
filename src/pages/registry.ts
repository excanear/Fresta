export const pages = [
  { id: "dashboard", name: "Dashboard" },
  { id: "analyze", name: "Analisar" },
  { id: "models", name: "Modelos de IA" },
  { id: "system", name: "Sistema" },
  { id: "settings", name: "Configurações" },
] as const;

/** The assistant opens from other pages, so it stays out of the menu. */
export type PageId = (typeof pages)[number]["id"] | "setup";
