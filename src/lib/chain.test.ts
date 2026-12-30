import { describe, expect, it } from "vitest";
import type { Assessment, Settings } from "./api";
import { type InferenceState, inferenceLink } from "./chain";
import { contextSize } from "./format";

const settings: Settings = { endpoint: "http://127.0.0.1:11434", model: "grande", isThisComputer: true, file: "" };
const model = (usable: boolean): Assessment => ({
  model: { name: "grande", sizeBytes: 1, parameters: 1, contextTokens: 131072, supportsTools: true, runsInCloud: false },
  usable, blockers: [], warnings: [],
});
const state = (change: Partial<InferenceState> = {}): InferenceState => ({
  settings, inventory: { version: "1", models: [model(true)] }, error: null, checking: false, ...change,
});

describe("inferenceLink", () => {
  it("is ready only with a chosen, installed and usable model", () => {
    expect(inferenceLink(state()).state).toBe("ready");
    expect(inferenceLink(state({ settings: { ...settings, model: null } })).state).toBe("attention");
    expect(inferenceLink(state({ inventory: { version: "1", models: [] } })).state).toBe("attention");
    expect(inferenceLink(state({ inventory: { version: "1", models: [model(false)] } })).state).toBe("attention");
  });

  it("never keeps an old ready state over an error or a check in progress", () => {
    const error = { code: "unreachable", message: "Sem resposta.", hint: null };
    expect(inferenceLink(state({ error }))).toMatchObject({ state: "attention", detail: "Sem resposta." });
    expect(inferenceLink(state({ checking: true })).state).toBe("checking");
  });
});

it("formats context the way the backend measures it", () => {
  expect(contextSize(32768)).toBe("32 mil tokens");
  expect(contextSize(null)).toBe("não informado");
});
