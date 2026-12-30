import type { SetupOverview, SetupProgress, SetupStep } from "./api";
import { gigabytes } from "./format";

export const stepText: Record<SetupStep, { name: string; detail: string }> = {
  windows: { name: "Suporte ao Linux no Windows", detail: "Ativa o WSL, da Microsoft. O Windows pede autorização de administrador e precisa reiniciar." },
  ubuntu: { name: "Ubuntu", detail: "O sistema onde o Strix roda, separado dos seus arquivos." },
  docker: { name: "Docker Desktop", detail: "Cria o ambiente isolado em que os testes são executados." },
  ollama: { name: "Ollama", detail: "Roda a IA neste computador." },
  strix: { name: "Strix", detail: "O agente oficial, na versão testada com este aplicativo." },
  sandbox: { name: "Ferramentas de teste", detail: "A imagem oficial que o Strix usa dentro do Docker." },
};

export function activityText({ step, activity, doneBytes, totalBytes }: SetupProgress): string {
  if (!step) return "Verificando o que falta…";
  const { name } = stepText[step];
  switch (activity) {
    case "checking": return `Verificando ${name}…`;
    case "waiting_permission": return "Esperando a autorização do Windows e ativando o WSL. Pode levar alguns minutos…";
    case "starting": return "Iniciando o Docker. Na primeira vez pode levar alguns minutos…";
    case "installing": return `Instalando ${name}. Não desligue o computador…`;
    case "downloading":
      if (totalBytes === 0) return `Preparando o download de ${name}…`;
      return doneBytes >= totalBytes ? `Conferindo ${name}…` : `Baixando ${name}: ${gigabytes(doneBytes)} de ${gigabytes(totalBytes)}`;
  }
}

export const missing = (overview: SetupOverview) => overview.steps.filter(({ state }) => state !== "done");

export const downloadTotal = (overview: SetupOverview) => overview.steps.reduce((sum, { downloadBytes }) => sum + downloadBytes, 0);
