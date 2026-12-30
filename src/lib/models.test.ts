import { expect, it } from "vitest";
import { memoryText, trialText } from "./models";

it("never says a model fits when the context would push it out", () => {
  const sixteen = 16 * 1024 ** 3;
  expect(memoryText(17.3, sixteen)).toContain("Não cabe");
  expect(memoryText(12.8, sixteen)).toContain("Provavelmente não cabe");
  expect(memoryText(12.8, 4 * sixteen)).toContain("Teste");
  expect(memoryText(12.8, null)).not.toContain("deste computador");
});

it("explains the trial and claims a graphics card only when measured", () => {
  const trial = { contextTokens: 98304, usedTool: true, readPerSecond: 45, writePerSecond: 7, gpuShare: null };
  expect(trialText(trial).join(" ")).toContain("cerca de 20 min");
  expect(trialText(trial).join(" ")).not.toContain("placa de vídeo");
  expect(trialText({ ...trial, usedTool: false, gpuShare: 0 }).join(" ")).toMatch(/Não usou.*só no processador/);
});
