import { useCallback, useEffect, useRef, useState } from "react";
import { type AppError, type SetupOverview, type SetupProgress, api, toAppError } from "./api";

/** Follows the installation from any page and looks at the computer again when it ends. */
export function useSetup(verifyAll: () => Promise<unknown>) {
  const [overview, setOverview] = useState<SetupOverview | null>(null);
  const [progress, setProgress] = useState<SetupProgress | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const timer = useRef(0);
  const verify = useRef(verifyAll);
  verify.current = verifyAll;

  const look = useCallback(async () => {
    setError(null);
    try {
      setOverview(await api.setupOverview());
    } catch (reason) {
      setError(toAppError(reason));
    }
  }, []);

  const follow = useCallback(async () => {
    window.clearTimeout(timer.current);
    let running = true;
    try {
      const current = await api.currentSetup();
      setProgress(current);
      running = current?.outcome === "running";
    } catch {
      // The next round tries again.
    }
    if (running) timer.current = window.setTimeout(() => void follow(), 500);
    else {
      await look();
      void verify.current();
    }
  }, [look]);

  useEffect(() => {
    void look();
    return () => window.clearTimeout(timer.current);
  }, [look]);

  const start = useCallback(async (acceptsLicense: boolean) => {
    await api.startSetup(acceptsLicense);
    await follow();
  }, [follow]);
  const reinstallStrix = useCallback(async () => {
    await api.reinstallStrix();
    void follow();
  }, [follow]);

  return { overview, progress, error, running: progress?.outcome === "running", look, start, reinstallStrix };
}

export type Setup = ReturnType<typeof useSetup>;
