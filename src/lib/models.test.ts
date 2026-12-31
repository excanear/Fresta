import { expect, it } from "vitest";
import { trialText } from "./models";

it("explains the trial and claims a graphics card only when measured", () => {
  const trial = { contextTokens: 98304, usedTool: true, readPerSecond: 45, writePerSecond: 7, gpuShare: null };
  expect(trialText(trial).join(" ")).toContain("cerca de 20 min");
  expect(trialText(trial).join(" ")).not.toContain("placa de vídeo");
  expect(trialText({ ...trial, usedTool: false, gpuShare: 0 }).join(" ")).toMatch(/Não usou.*só no processador/);
});
