import { useCallback, useEffect, useState } from "react";
import { Chain } from "../components/Chain";
import { Button, ErrorNote, Facts, Page } from "../components/ui";
import { type AppError, type Computer, type Distribution, api, toAppError } from "../lib/api";
import { gigabytes } from "../lib/format";
import type { Environment } from "../lib/useEnvironment";
import type { Setup } from "../lib/useSetup";
import type { PageId } from "./registry";

export function SystemPage({ environment, setup, open }: { environment: Environment; setup: Setup; open: (page: PageId) => void }) {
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
    <Page title="Sistema" intro="O estado real de cada componente. Verificar abre o Ubuntu se ele estiver parado, mas não inicia o Docker nem o Ollama.">
      <section>
        <div className="mb-5 flex items-center justify-between gap-4">
          <h2>Componentes</h2>
          <Button disabled={environment.verifying} onClick={() => void environment.verifyAll()}>{environment.verifying ? "Verificando…" : "Verificar de novo"}</Button>
        </div>
        <Chain environment={environment} open={open} />
      </section>
      <DistributionChoice environment={environment} />
      <Repair setup={setup} open={open} />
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

function Repair({ setup, open }: { setup: Setup; open: (page: PageId) => void }) {
  const [error, setError] = useState<AppError | null>(null);
  const reinstall = async () => {
    setError(null);
    try {
      await setup.reinstallStrix();
      open("setup");
    } catch (reason) {
      setError(toAppError(reason));
    }
  };
  return (
    <section>
      <h2>Reparar</h2>
      <p className="mt-2 max-w-[65ch] text-mist">O assistente encontra e instala o que falta. Reinstalar o Strix troca só o programa e mantém avaliações e configurações.</p>
      <div className="mt-4 flex flex-wrap gap-3">
        <Button onClick={() => open("setup")}>Abrir o assistente</Button>
        <Button disabled={setup.running} onClick={() => void reinstall()}>Reinstalar o Strix</Button>
      </div>
      {error && <div className="mt-4"><ErrorNote error={error} /></div>}
    </section>
  );
}

/** Only worth showing when there is something to choose. */
function DistributionChoice({ environment }: { environment: Environment }) {
  const [all, setAll] = useState<Distribution[]>([]);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => {
    api.listDistributions().then(setAll, (reason) => setError(toAppError(reason)));
  }, []);
  const saved = environment.inference.settings?.distribution ?? null;
  const current = saved ?? all.find((item) => item.isDefault)?.name ?? all[0]?.name ?? "";
  const missing = saved !== null && !all.some((item) => item.name === saved);
  if (error) return <ErrorNote error={error} />;
  if (all.length < 2 && !missing) return null;
  const choose = async (name: string) => {
    setError(null);
    try {
      await environment.chooseDistribution(name);
    } catch (reason) {
      setError(toAppError(reason));
    }
  };
  return (
    <section>
      <h2><label htmlFor="distribution">Distribuição com o Strix</label></h2>
      <select id="distribution" className="mt-3 h-10 w-full max-w-sm rounded-md border border-line bg-perch px-3" disabled={environment.verifying} value={current} onChange={(event) => void choose(event.target.value)}>
        {missing && <option value={saved} disabled>{saved} (removida)</option>}
        {all.map((item) => <option key={item.name} value={item.name}>{item.name}</option>)}
      </select>
    </section>
  );
}
