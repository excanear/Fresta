import type { Trial } from "./api";

/** Size, tool support and context were read from the public Ollama library on 2026-12-30. */
export const suggestions = [
  { name: "gpt-oss:20b", gigabytes: 12.8, note: "O menor da lista. Com 21 bilhões de parâmetros, pode errar mais." },
  { name: "qwen3:30b", gigabytes: 17.3, note: "30 bilhões de parâmetros, o tamanho a partir do qual o Strix costuma errar menos." },
  { name: "qwen3-next:80b", gigabytes: 46.9, note: "Para máquinas com muita memória." },
  { name: "gpt-oss:120b", gigabytes: 60.9, note: "Para servidores e estações de trabalho." },
];

/** The file must fit in memory, and the context needs room on top of it. */
export function memoryText(gigabytes: number, computerBytes: number | null): string {
  if (computerBytes === null) return "Precisa de mais memória do que o tamanho do arquivo.";
  const memory = computerBytes / 1024 ** 3;
  if (gigabytes >= memory) return "Não cabe na memória deste computador.";
  if (gigabytes >= memory * 0.7) return "Provavelmente não cabe na memória deste computador, porque o contexto ocupa espaço além do arquivo.";
  return "O arquivo cabe na memória deste computador. Teste o modelo depois de baixar.";
}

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
