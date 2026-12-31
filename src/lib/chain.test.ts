import { describe, expect, it } from "vitest";
import type { Assessment, Check, Settings } from "./api";
import { type ExternalState, type InferenceState, type Part, aiLink, externalLink, partLink } from "./chain";
import { contextSize } from "./format";

const settings: Settings = { endpoint: "http://127.0.0.1:11434", model: "grande", distribution: null, autoStart: true, provider: "ollama", externalModel: null, budgetUsd: 5, acceptsExternal: false, acceptsFree: false, isThisComputer: true, file: "" };
const model = (usable: boolean): Assessment => ({
  model: { name: "grande", sizeBytes: 1, parameters: 1, contextTokens: 131072, supportsTools: true, runsInCloud: false },
  usable, blockers: [], warnings: [],
});
const state = (change: Partial<InferenceState> = {}): InferenceState => ({
  settings, inventory: { version: "1", models: [model(true)] }, error: null, checking: false, ...change,
});
const check = (change: Partial<Check> = {}): Check => ({ state: "ready", detail: "ok", hint: null, action: null, ...change });
const part = (change: Partial<Part> = {}): Part => ({ check: check(), busy: null, error: null, ...change });
const failure = { code: "unreachable", message: "Sem resposta.", hint: null };

describe("partLink", () => {
  it("never shows an old result while checking or after a failure", () => {
    expect(partLink("Docker", part({ busy: "Iniciando…" })).state).toBe("checking");
    expect(partLink("Docker", part({ error: failure }))).toMatchObject({ state: "attention", detail: "Sem resposta." });
    expect(partLink("Docker", part({ check: null })).state).toBe("checking");
  });

  it("keeps the start button after a failed start", () => {
    const stopped = check({ state: "attention", action: "start_docker" });
    expect(partLink("Docker", part({ check: stopped, error: failure })).action).toBe("start_docker");
  });
});

describe("aiLink", () => {
  it("is ready only with a chosen, installed, usable and reachable model", () => {
    expect(aiLink(state(), part()).state).toBe("ready");
    expect(aiLink(state({ settings: { ...settings, model: null } }), part()).state).toBe("attention");
    expect(aiLink(state({ inventory: { version: "1", models: [] } }), part()).state).toBe("attention");
    expect(aiLink(state({ inventory: { version: "1", models: [model(false)] } }), part()).state).toBe("attention");
    expect(aiLink(state(), part({ check: check({ state: "attention" }) })).state).toBe("attention");
    expect(aiLink(state(), part({ check: check({ state: "blocked" }) })).state).toBe("unavailable");
    expect(aiLink(state(), part({ check: null })).state).toBe("checking");
  });

  it("offers to start a stopped local Ollama, otherwise the settings", () => {
    const stopped = part({ check: check({ state: "blocked", action: "start_ollama" }) });
    expect(aiLink(state({ error: failure }), stopped).action).toBe("start_ollama");
    expect(aiLink(state({ error: failure }), part({ check: null })).action).toBe("configure_model");
  });

  it("never keeps an old ready state over a check in progress", () => {
    expect(aiLink(state({ checking: true }), part()).state).toBe("checking");
  });
});

describe("externalLink", () => {
  const glm = { id: "z-ai/glm-5.3", name: "GLM", contextTokens: 1, inputPrice: 1, outputPrice: 1, recommended: true, free: false, warning: null };
  const chosen: Settings = { ...settings, provider: "openrouter", externalModel: glm.id };
  const online = (change: Partial<ExternalState> = {}): ExternalState => ({ hasKey: true, hosted: { models: [glm], remainingUsd: null, freeRequests: null }, error: null, checking: false, ...change });

  it("is ready only with a key, an offered model and a path to it", () => {
    expect(externalLink(chosen, online(), part()).state).toBe("ready");
    expect(externalLink(chosen, online({ hasKey: false, hosted: null }), part())).toMatchObject({ state: "attention", action: "configure_model" });
    expect(externalLink({ ...chosen, externalModel: null }, online(), part()).state).toBe("attention");
    expect(externalLink({ ...chosen, externalModel: "a/sumiu" }, online(), part()).state).toBe("attention");
    const free = { ...glm, id: "z-ai/glm-5.3:free", free: true };
    const left = (remaining: number) => online({ hosted: { models: [free], remainingUsd: null, freeRequests: { limit: 50, remaining } } });
    expect(externalLink({ ...chosen, externalModel: free.id }, left(3), part()).state).toBe("ready");
    expect(externalLink({ ...chosen, externalModel: free.id }, left(0), part()).state).toBe("attention");
    expect(externalLink(chosen, online({ error: failure }), part()).state).toBe("attention");
    expect(externalLink(chosen, online(), part({ check: check({ state: "attention" }) })).state).toBe("attention");
    expect(externalLink(chosen, online({ checking: true }), part()).state).toBe("checking");
  });
});

it("formats context the way the backend measures it", () => {
  expect(contextSize(32768)).toBe("32 mil tokens");
  expect(contextSize(null)).toBe("não informado");
});
