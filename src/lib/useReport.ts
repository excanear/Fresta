import { useEffect, useState } from "react";
import { type AppError, type Report, api, toAppError } from "./api";

export function useReport(id: string) {
  const [report, setReport] = useState<Report | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => {
    let gone = false;
    setReport(null);
    setError(null);
    api.loadReport(id).then((found) => { if (!gone) setReport(found); }, (reason) => { if (!gone) setError(toAppError(reason)); });
    return () => { gone = true; };
  }, [id]);
  return { report, error };
}
