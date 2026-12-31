import { invoke } from "@tauri-apps/api/core";

export type Provider = "ollama" | "openrouter";

export interface Settings {
  endpoint: string;
  model: string | null;
  distribution: string | null;
  autoStart: boolean;
  provider: Provider;
  externalModel: string | null;
  budgetUsd: number;
  acceptsExternal: boolean;
  acceptsFree: boolean;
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

export interface HostedModel {
  id: string;
  name: string;
  contextTokens: number;
  /** US dollars per million tokens. */
  inputPrice: number;
  outputPrice: number;
  recommended: boolean;
  free: boolean;
  warning: string | null;
}

export interface Hosted {
  models: HostedModel[];
  remainingUsd: number | null;
  /** Requests to free models left today, for the whole account. */
  freeRequests: { limit: number; remaining: number } | null;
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
  action: "start_docker" | "start_ollama" | "install" | null;
}

export interface Distribution {
  name: string;
  wslVersion: number;
  isDefault: boolean;
}

export type TargetKind = "web" | "folder";
export type Mode = "quick" | "standard" | "deep";

/** What the person asks the launcher to open Strix on. */
export interface LaunchTarget {
  folder: boolean;
  target: string;
  mode: Mode;
  instruction: string;
  budgetUsd: number | null;
}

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
  outOfMemory: boolean;
  outOfBudget: boolean;
  outOfRequests: boolean;
  /** US dollars. Zero with local AI. */
  cost: number;
}

export interface Live {
  id: string;
  phase: "loading_model" | "connecting" | "copying" | "running" | "stopping";
  aiResponding: boolean;
  evaluation: Evaluation | null;
}

export interface Finding {
  id: string;
  title: string;
  severity: string;
  description: string;
  impact: string;
  target: string;
  technicalAnalysis: string;
  pocDescription: string;
  pocScriptCode: string;
  remediationSteps: string;
  evidence: string;
  assumptions: string;
  counterevidence: string;
  confidence: string;
  severityChangeConditions: string;
  fixEffort: string;
  fixVerification: string;
  cvss: string;
  endpoint: string;
  method: string;
  cwe: string;
  cve: string;
  timestamp: string;
  package: string;
  fixedVersion: string;
  locations: { file: string; line: number | null; snippet: string; before: string; after: string }[];
}

export interface Report {
  evaluation: Evaluation;
  sections: { executiveSummary: string; methodology: string; technicalAnalysis: string; recommendations: string };
  findings: Finding[];
  coverage: { surface: string; risk: string; outcome: string; evidence: string }[];
}

export type ExportFormat = "markdown" | "csv" | "sarif" | "json";

export interface Download {
  name: string;
  state: "running" | "done" | "cancelled" | "failed";
  doneBytes: number;
  totalBytes: number;
  error: AppError | null;
}

export interface Trial {
  contextTokens: number;
  usedTool: boolean;
  readPerSecond: number | null;
  writePerSecond: number | null;
  gpuShare: number | null;
}

export type SetupStep = "windows" | "ubuntu" | "docker" | "ollama" | "strix" | "sandbox";

export interface SetupOverview {
  steps: { step: SetupStep; state: "done" | "needed" | "unchecked" | "blocked"; downloadBytes: number; problem: AppError | null }[];
  restartNeeded: boolean;
  license: string;
}

export interface SetupProgress {
  outcome: "running" | "finished" | "restart" | "cancelled" | "failed";
  step: SetupStep | null;
  activity: "checking" | "downloading" | "installing" | "waiting_permission" | "starting";
  doneBytes: number;
  totalBytes: number;
  error: AppError | null;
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
  return { code: "internal", message: "O aplicativo não conseguiu concluir a operação.", hint: "Feche e abra o Fresta Intelligence de novo." };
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
  launchStrix: (target: LaunchTarget) => invoke<void>("launch_strix", { target }),
  startEvaluation: (request: EvaluationRequest) => invoke<string>("start_evaluation", { request }),
  resumeEvaluation: (id: string) => invoke<string>("resume_evaluation", { id }),
  stopEvaluation: () => invoke<void>("stop_evaluation"),
  currentEvaluation: () => invoke<{ live: Live | null; wantsToClose: boolean }>("current_evaluation"),
  listEvaluations: () => invoke<Evaluation[]>("list_evaluations"),
  showEvaluation: (id: string) => invoke<Evaluation>("show_evaluation", { id }),
  closingRequested: () => invoke<boolean>("closing_requested"),
  answerClose: (close: boolean) => invoke<void>("answer_close", { close }),
  loadReport: (id: string) => invoke<Report>("load_report", { id }),
  exportReport: (id: string, format: ExportFormat) => invoke<string | null>("export_report", { id, format }),
  startDownload: (name: string) => invoke<void>("start_download", { name }),
  cancelDownload: () => invoke<void>("cancel_download"),
  currentDownload: () => invoke<Download | null>("current_download"),
  tryModel: (name: string) => invoke<Trial>("try_model", { name }),
  removeModel: (name: string) => invoke<Settings>("remove_model", { name }),
  setupOverview: () => invoke<SetupOverview>("setup_overview"),
  startSetup: (acceptsLicense: boolean) => invoke<void>("start_setup", { acceptsLicense }),
  reinstallStrix: () => invoke<void>("reinstall_strix"),
  cancelSetup: () => invoke<void>("cancel_setup"),
  currentSetup: () => invoke<SetupProgress | null>("current_setup"),
  restartWindows: () => invoke<void>("restart_windows"),
  openDockerLicense: () => invoke<void>("open_docker_license"),
  createdEnvironment: () => invoke<string | null>("created_environment"),
  removeEnvironment: () => invoke<void>("remove_environment"),
  externalStatus: () => invoke<boolean>("external_status"),
  checkExternal: () => invoke<Hosted>("check_external"),
  saveExternalKey: (key: string) => invoke<Hosted>("save_external_key", { key }),
  removeExternalKey: () => invoke<void>("remove_external_key"),
  chooseProvider: (provider: Provider, accepts: boolean) => invoke<Settings>("choose_provider", { provider, accepts }),
  selectExternalModel: (id: string, accepts: boolean) => invoke<Settings>("select_external_model", { id, accepts }),
  setBudget: (dollars: number) => invoke<Settings>("set_budget", { dollars }),
};
