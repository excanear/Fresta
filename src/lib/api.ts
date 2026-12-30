import { invoke } from "@tauri-apps/api/core";

export interface Settings {
  endpoint: string;
  model: string | null;
  distribution: string | null;
  autoStart: boolean;
  isThisComputer: boolean;
  file: string;
}

export interface Assessment {
  model: {
    name: string;
    sizeBytes: number;
    parameters: number | null;
    contextTokens: number | null;
    supportsTools: boolean | null;
    runsInCloud: boolean;
  };
  usable: boolean;
  blockers: string[];
  warnings: string[];
}

export interface Inventory {
  version: string;
  models: Assessment[];
}

export interface Computer {
  system: string | null;
  build: string | null;
  architecture: string;
  processor: string | null;
  threads: number;
  memoryTotalBytes: number;
  memoryAvailableBytes: number;
  disks: { mount: string; freeBytes: number; totalBytes: number }[];
}

export interface Check {
  state: "ready" | "attention" | "blocked";
  detail: string;
  hint: string | null;
  action: "start_docker" | "start_ollama" | null;
}

export interface Distribution {
  name: string;
  wslVersion: number;
  isDefault: boolean;
}

export type TargetKind = "web" | "folder";
export type Mode = "quick" | "standard" | "deep";

export interface EvaluationRequest {
  kind: TargetKind;
  target: string;
  mode: Mode;
  notes: string;
  authorized: boolean;
}

export interface Step {
  id: number;
  agent: string;
  when: string;
  tool: string;
  text: string;
}

export interface Evaluation {
  id: string;
  kind: TargetKind;
  target: string;
  mode: Mode;
  notes: string;
  model: string;
  createdAt: string;
  endedAt: string | null;
  state: "running" | "completed" | "stopped" | "interrupted" | "failed";
  canResume: boolean;
  findings: { id: string; title: string; severity: string }[];
  requests: number;
  tokens: number;
  agents: { name: string; status: string }[];
  activity: Step[];
  technical: string;
}

export interface Live {
  id: string;
  phase: "loading_model" | "connecting" | "copying" | "running" | "stopping";
  aiResponding: boolean;
  evaluation: Evaluation | null;
}

export interface AppError {
  code: string;
  message: string;
  hint: string | null;
}

export function toAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error && "message" in error) {
    return error as AppError;
  }
  return { code: "internal", message: "O aplicativo não conseguiu concluir a operação.", hint: "Feche e abra o Strix Desktop de novo." };
}

export const api = {
  getComputer: () => invoke<Computer>("get_computer"),
  getSettings: () => invoke<Settings>("get_settings"),
  checkInference: (address: string) => invoke<Inventory>("check_inference", { address }),
  saveEndpoint: (address: string) => invoke<Settings>("save_endpoint", { address }),
  selectModel: (name: string) => invoke<Settings>("select_model", { name }),
  listDistributions: () => invoke<Distribution[]>("list_distributions"),
  chooseDistribution: (name: string) => invoke<Settings>("choose_distribution", { name }),
  setAutoStart: (enabled: boolean) => invoke<Settings>("set_auto_start", { enabled }),
  checkUbuntu: () => invoke<Check>("check_ubuntu"),
  checkDocker: () => invoke<Check>("check_docker"),
  checkStrix: () => invoke<Check>("check_strix"),
  checkAiPath: () => invoke<Check>("check_ai_path"),
  startDocker: () => invoke<void>("start_docker"),
  startOllama: () => invoke<void>("start_ollama"),
  chooseFolder: () => invoke<string | null>("choose_folder"),
  startEvaluation: (request: EvaluationRequest) => invoke<string>("start_evaluation", { request }),
  resumeEvaluation: (id: string) => invoke<string>("resume_evaluation", { id }),
  stopEvaluation: () => invoke<void>("stop_evaluation"),
  currentEvaluation: () => invoke<{ live: Live | null; wantsToClose: boolean }>("current_evaluation"),
  listEvaluations: () => invoke<Evaluation[]>("list_evaluations"),
  showEvaluation: (id: string) => invoke<Evaluation>("show_evaluation", { id }),
  answerClose: (close: boolean) => invoke<void>("answer_close", { close }),
};
