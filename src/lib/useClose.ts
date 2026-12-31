import { useEffect, useState } from "react";
import { api } from "./api";

/** Polls whether the person tried to close the window during an installation. */
export function useClose() {
  const [wantsToClose, setWantsToClose] = useState(false);
  useEffect(() => {
    let timer = 0;
    let gone = false;
    const poll = async () => {
      try {
        const wants = await api.closingRequested();
        if (!gone) setWantsToClose(wants);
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
  }, []);
  return wantsToClose;
}
