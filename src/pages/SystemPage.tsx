import { useCallback, useEffect, useState } from "react";
import { Button, ErrorNote, Facts, Page } from "../components/ui";
import { type AppError, type Computer, api, toAppError } from "../lib/api";
import { gigabytes } from "../lib/format";

export function SystemPage() {
  const [computer, setComputer] = useState<Computer | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [busy, setBusy] = useState(true);
  const read = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      setComputer(await api.getComputer());
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setBusy(false);
    }
  }, []);
  useEffect(() => void read(), [read]);
  return (
    <Page title="Sistema" intro="Dados lidos deste computador. A verificação do Ubuntu, do Docker e do Strix ainda não existe nesta versão.">
      <section>
        <div className="flex items-center justify-between gap-4">
          <h2>Este computador</h2>
          <Button disabled={busy} onClick={() => void read()}>{busy ? "Lendo…" : "Ler de novo"}</Button>
        </div>
        {error && <div className="mt-4"><ErrorNote error={error} /></div>}
        {computer && (
          <Facts
            items={[
              ["Windows", [computer.system, computer.build && `compilação ${computer.build}`].filter(Boolean).join(", ") || "não informado"],
              ["Arquitetura", computer.architecture],
              ["Processador", `${computer.processor ?? "não informado"}, ${computer.threads} threads`],
              ["Memória", `${gigabytes(computer.memoryAvailableBytes)} disponíveis de ${gigabytes(computer.memoryTotalBytes)}`],
              ...computer.disks.map((disk): [string, string] => [`Disco ${disk.mount}`, `${gigabytes(disk.freeBytes)} livres de ${gigabytes(disk.totalBytes)}`]),
            ]}
          />
        )}
      </section>
    </Page>
  );
}
