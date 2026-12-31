import { useCallback, useRef, useState } from "react";
import { type AppError, type Settings, api, toAppError } from "./api";
import type { InferenceState } from "./chain";

/** Single source of truth for where inference runs. Late replies from an older check are dropped. */
export function useInference() {
  const [state, setState] = useState<InferenceState>({ settings: null, inventory: null, error: null, checking: true });
  /** A refused address. The saved machine is untouched, so this stays out of `state`. */
  const [addressError, setAddressError] = useState<AppError | null>(null);
  const latest = useRef(0);

  /** Resolves to the settings in force, or `null` when they could not be read or saved. */
  const run = useCallback(async (address?: string): Promise<Settings | null> => {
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
        return null;
      }
    }
    apply({ checking: true, error: null });
    let settings: Settings | null = null;
    try {
      settings = saved ?? (await api.getSettings());
      apply({ settings, inventory: null });
      if (settings.provider !== "ollama") {
        apply({ checking: false });
        return settings;
      }
      const inventory = await api.checkInference(settings.endpoint);
      apply({ inventory, checking: false });
    } catch (error) {
      apply({ error: toAppError(error), checking: false });
    }
    return settings;
  }, []);

  const setSettings = useCallback((settings: Settings) => setState((current) => ({ ...current, settings })), []);
  const selectModel = useCallback(async (name: string) => setSettings(await api.selectModel(name)), [setSettings]);

  const removeModel = useCallback(async (name: string) => {
    setSettings(await api.removeModel(name));
    await run();
  }, [run, setSettings]);

  return { ...state, addressError, check: run, selectModel, removeModel, setSettings };
}

export type Inference = ReturnType<typeof useInference>;
