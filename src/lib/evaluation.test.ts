import { expect, it } from "vitest";
import { bySeverity, resultText, showDate, stateName, toolText } from "./evaluation";

const finding = (severity: string) => ({ id: severity, title: severity, severity });

it("never presents an empty result as proof of safety", () => {
  expect(resultText({ state: "completed", findings: [] })).toContain("não prova");
  expect(resultText({ state: "failed", findings: [] })).toContain("não foi avaliado por completo");
  expect(resultText({ state: "stopped", findings: [finding("high")] })).toBe("1 falha registrada");
});

it("puts the most severe first and never hides an unknown severity", () => {
  const order = bySeverity(["low", "none", "critical", "novidade", "High"].map(finding)).map((item) => item.severity);
  expect(order).toEqual(["novidade", "critical", "High", "low", "none"]);
});

it("copes with tools and dates it does not know", () => {
  expect(toolText("ferramenta_nova")).toContain("ferramenta_nova");
  expect(showDate("ontem")).toBe("");
});

it("does not blame the person for a stop at a limit", () => {
  const stopped = { state: "stopped", outOfBudget: false, outOfRequests: false, outOfMemory: false } as const;
  expect(stateName(stopped)).toBe("Parada por você");
  expect(stateName({ ...stopped, outOfRequests: true })).toBe("Parada no limite de pedidos");
  expect(stateName({ ...stopped, state: "completed", outOfMemory: true })).toBe("Concluída");
});
