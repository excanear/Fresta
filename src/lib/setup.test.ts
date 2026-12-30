import { expect, it } from "vitest";
import type { SetupProgress } from "./api";
import { activityText, downloadTotal, missing } from "./setup";

const progress: SetupProgress = { outcome: "running", step: "docker", activity: "downloading", doneBytes: 0, totalBytes: 0, error: null };

it("never shows a finished download as still running or installed", () => {
  const gib = 1024 ** 3;
  expect(activityText(progress)).toContain("Preparando");
  expect(activityText({ ...progress, doneBytes: gib, totalBytes: 2 * gib })).toBe("Baixando Docker Desktop: 1 GB de 2 GB");
  expect(activityText({ ...progress, doneBytes: gib, totalBytes: gib })).toContain("Conferindo");
  expect(activityText({ ...progress, step: null })).toContain("Verificando");
});

it("counts blocked steps as missing", () => {
  const overview = { restartNeeded: false, license: "", steps: [
    { step: "windows", state: "blocked", downloadBytes: 5, problem: null },
    { step: "ubuntu", state: "needed", downloadBytes: 7, problem: null },
    { step: "docker", state: "done", downloadBytes: 0, problem: null },
  ] } as const;
  const copy = { ...overview, steps: [...overview.steps] };
  expect(missing(copy).map(({ step }) => step)).toEqual(["windows", "ubuntu"]);
  expect(downloadTotal(copy)).toBe(12);
});
