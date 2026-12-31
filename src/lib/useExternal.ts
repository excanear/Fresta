import { useCallback, useRef, useState } from "react";
import { api, toAppError } from "./api";
import type { ExternalState } from "./chain";

/** The key itself never comes back from Windows, only whether there is one. */
export function useExternal() {
  const [state, setState] = useState<ExternalState>({ hasKey: null, hosted: null, error: null, checking: false });
  const latest = useRef(0);

  const check = useCallback(async () => {
    const turn = ++latest.current;
    const apply = (change: Partial<ExternalState>) => {
      if (turn === latest.current) setState((current) => ({ ...current, ...change }));
    };
    apply({ checking: true, error: null });
    try {
      const hasKey = await api.externalStatus();
      apply({ hasKey, hosted: null });
      if (hasKey) apply({ hosted: await api.checkExternal() });
    } catch (error) {
      apply({ error: toAppError(error) });
    }
    apply({ checking: false });
  }, []);

  const saveKey = useCallback(async (key: string) => {
    const hosted = await api.saveExternalKey(key);
    latest.current++;
    setState({ hasKey: true, hosted, error: null, checking: false });
    return hosted;
  }, []);

  const removeKey = useCallback(async () => {
    await api.removeExternalKey();
    latest.current++;
    setState({ hasKey: false, hosted: null, error: null, checking: false });
  }, []);

  return { ...state, check, saveKey, removeKey };
}
