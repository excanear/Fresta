import { useCallback, useEffect, useRef, useState } from "react";
import { type AppError, type Settings, api, toAppError } from "./api";
import type { InferenceState } from "./chain";

/** Single source of truth for where inference runs. Late replies from an older check are dropped. */
export function useInference() {
  const [state, setState] = useState<InferenceState>({ settings: null, inventory: null, error: null, checking: true });
  /** A refused address. The saved machine is untouched, so this stays out of `state`. */
  const [addressError, setAddressError] = useState<AppError | null>(null);
  const latest = useRef(0);

  const run = useCallback(async (address?: string) => {
    const turn = ++latest.current;
    const apply = (change: Partial<InferenceState>) => {
      if (turn === latest.current) setState((current) => ({ ...current, ...change }));
    };
    setAddressError(null);
    let saved: Settings | undefined;
    if (address !== undefined) {
      try {
        saved = await api.saveEndpoint(address);
      } catch (error) {
        if (turn === latest.current) setAddressError(toAppError(error));
        return;
      }
    }
    apply({ checking: true, error: null });
    try {
      const settings = saved ?? (await api.getSettings());
      apply({ settings, inventory: null });
      const inventory = await api.checkInference(settings.endpoint);
      apply({ inventory, checking: false });
    } catch (error) {
      apply({ error: toAppError(error), checking: false });
    }
  }, []);

  useEffect(() => void run(), [run]);

  const selectModel = useCallback(async (name: string) => {
    const settings = await api.selectModel(name);
    setState((current) => ({ ...current, settings }));
  }, []);

  return { ...state, addressError, check: run, selectModel };
}

export type Inference = ReturnType<typeof useInference>;
