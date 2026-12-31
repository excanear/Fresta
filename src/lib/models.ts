import type { Trial } from "./api";

/** Strix 1.8.1 opens every agent with about 54,000 tokens (measured). */
const FIRST_REQUEST_TOKENS = 54_000;

const whole = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 0 });

export function trialText({ usedTool, readPerSecond, writePerSecond, gpuShare }: Trial): string[] {
  const lines = [usedTool ? "Usou a ferramenta como pedido." : "Não usou a ferramenta como pedido. O Strix provavelmente não vai funcionar com este modelo."];
  if (readPerSecond) {
    const minutes = FIRST_REQUEST_TOKENS / readPerSecond / 60;
    lines.push(`Lê ${whole.format(readPerSecond)} tokens por segundo. Nesse ritmo, cada agente do Strix leva ${minutes < 1 ? "menos de 1 minuto" : `cerca de ${whole.format(minutes)} min`} para ler as instruções iniciais.`);
  }
  if (writePerSecond) lines.push(`Escreve ${whole.format(writePerSecond)} tokens por segundo.`);
  if (gpuShare !== null) lines.push(gpuShare >= 0.995 ? "Roda inteiro na placa de vídeo." : gpuShare <= 0.005 ? "Roda só no processador." : `${whole.format(gpuShare * 100)}% do modelo está na placa de vídeo. O resto usa o processador e fica mais lento.`);
  return lines;
}
