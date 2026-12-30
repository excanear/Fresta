const number = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 1 });

export function gigabytes(bytes: number): string {
  return `${number.format(bytes / 1024 ** 3)} GB`;
}

export function contextSize(tokens: number | null): string {
  return tokens === null ? "não informado" : `${number.format(Math.floor(tokens / 1024))} mil tokens`;
}

export function parameterCount(count: number | null): string {
  return count === null ? "não informado" : `${number.format(count / 1e9)} bilhões`;
}
