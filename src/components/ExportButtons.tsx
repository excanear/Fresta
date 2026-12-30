import { useState } from "react";
import { type AppError, type ExportFormat, api, toAppError } from "../lib/api";
import { Button, ErrorNote } from "./ui";

const formats: { id: ExportFormat; name: string; needsFindings: boolean }[] = [
  { id: "markdown", name: "Relatório (Markdown)", needsFindings: false },
  { id: "csv", name: "Planilha (CSV)", needsFindings: true },
  { id: "json", name: "Dados (JSON)", needsFindings: true },
  { id: "sarif", name: "SARIF", needsFindings: true },
];

export function ExportButtons({ evaluation, hasFindings }: { evaluation: string; hasFindings: boolean }) {
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const save = async (format: ExportFormat) => {
    setBusy(true);
    setSaved(null);
    setError(null);
    try {
      setSaved(await api.exportReport(evaluation, format));
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section>
      <h2>Exportar</h2>
      <p className="mt-2 max-w-[65ch] text-mist">O arquivo pode conter dados do alvo e instruções de ataque. Guarde em local seguro.{hasFindings && " O SARIF serve para importar as falhas em ferramentas de código, como o GitHub."}</p>
      <div className="mt-4 flex flex-wrap gap-3">
        {formats.filter((format) => hasFindings || !format.needsFindings).map(({ id, name }) => <Button key={id} disabled={busy} onClick={() => void save(id)}>{name}</Button>)}
      </div>
      <p className="mt-3 max-w-[65ch] text-mist">Se o Windows disser que o arquivo não foi encontrado ao salvar, a proteção contra ransomware está bloqueando a pasta. Escolha outra, como Downloads.</p>
      <p aria-live="polite" className="mt-3 break-all">{saved && `Salvo em ${saved}`}</p>
      {error && <ErrorNote error={error} />}
    </section>
  );
}
