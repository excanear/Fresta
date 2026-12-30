import { useCallback, useEffect, useRef, useState } from "react";
import { type Download, api } from "./api";

/** Follows the download from any page and reads the models again when it ends. */
export function useDownload(refresh: () => Promise<unknown>) {
  const [download, setDownload] = useState<Download | null>(null);
  const timer = useRef(0);

  const follow = useCallback(async () => {
    window.clearTimeout(timer.current);
    try {
      const current = await api.currentDownload();
      setDownload(current);
      if (current?.state === "done") await refresh();
      if (current?.state !== "running") return;
    } catch {
      // The next round tries again.
    }
    timer.current = window.setTimeout(() => void follow(), 1000);
  }, [refresh]);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const start = useCallback(async (name: string) => {
    await api.startDownload(name);
    await follow();
  }, [follow]);
  const cancel = useCallback(async () => {
    await api.cancelDownload();
    await follow();
  }, [follow]);

  return { download, start, cancel };
}

export type Downloads = ReturnType<typeof useDownload>;
