import { useCallback, useEffect, useRef, useState } from "react";
import { type AppError, type Evaluation, type Live, api, toAppError } from "./api";

/** Follows the running evaluation and reloads the history whenever one ends. */
export function useEvaluations() {
  const [live, setLive] = useState<Live | null>(null);
  const [wantsToClose, setWantsToClose] = useState(false);
  const [history, setHistory] = useState<Evaluation[] | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const previous = useRef<string | null>(null);
  const round = useRef(0);

  const reload = useCallback(async () => {
    const mine = ++round.current;
    try {
      const found = await api.listEvaluations();
      if (mine === round.current) {
        setHistory(found);
        setError(null);
      }
    } catch (reason) {
      if (mine === round.current) setError(toAppError(reason));
    }
  }, []);

  useEffect(() => {
    let timer = 0;
    let gone = false;
    const poll = async () => {
      try {
        const current = await api.currentEvaluation();
        if (gone) return;
        // Equal reports keep the same object, so nothing is drawn again.
        setLive((old) => (JSON.stringify(old) === JSON.stringify(current.live) ? old : current.live));
        setWantsToClose(current.wantsToClose);
        const id = current.live?.id ?? null;
        if (previous.current && previous.current !== id) void reload();
        previous.current = id;
      } catch {
        // The next round tries again.
      }
      if (!gone) timer = window.setTimeout(poll, 1000);
    };
    void poll();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, [reload]);

  return { live, wantsToClose, history, error, reload };
}

export type Evaluations = ReturnType<typeof useEvaluations>;
