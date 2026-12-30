import { type FormEvent, useEffect, useState } from "react";
import { Button, ErrorNote } from "../components/ui";
import { type AppError, type Download, api, toAppError } from "../lib/api";
import { gigabytes } from "../lib/format";
import { memoryText, suggestions } from "../lib/models";
import type { Downloads } from "../lib/useDownload";

export function ModelDownload({ downloads, installed, here }: { downloads: Downloads; installed: string[]; here: boolean }) {
  const { download, start, cancel } = downloads;
  const [other, setOther] = useState("");
  const [memory, setMemory] = useState<number | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const busy = download?.state === "running";
  useEffect(() => { api.getComputer().then((computer) => setMemory(computer.memoryTotalBytes), () => setMemory(null)); }, []);
  const begin = async (name: string) => {
    setError(null);
    try {
      await start(name);
    } catch (reason) {
      setError(toAppError(reason));
    }
  };
  return (
    <section>
      <h2>Baixar um modelo</h2>
      <p className="mt-2 max-w-[65ch] text-mist">O download vem do catálogo público do Ollama e fica {here ? "neste computador" : "na máquina onde o Ollama roda"}. Estes modelos declaram contexto e ferramentas suficientes, mas ainda não foram testados com o Strix.</p>
      {download && <Progress download={download} installed={installed.includes(download.name)} cancel={() => void cancel()} />}
      {error && <div className="mt-4"><ErrorNote error={error} /></div>}
      <ul className="mt-3 divide-y divide-line">
        {suggestions.map(({ name, gigabytes: size, note }) => (
          <li key={name} className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3 py-5">
            <div className="min-w-0 flex-1 basis-80">
              <h3 className="font-semibold">{name}</h3>
              <p className="mt-1 text-mist">Tamanho: {gigabytes(size * 1024 ** 3)}. {memoryText(size, here ? memory : null)}</p>
              <p className="mt-2 max-w-[65ch]">{note}</p>
            </div>
            {installed.includes(name) ? <p className="font-medium text-sage">Instalado</p> : <Button disabled={busy} aria-label={`Baixar ${name}`} onClick={() => void begin(name)}>Baixar</Button>}
          </li>
        ))}
      </ul>
      <form className="mt-2 max-w-md" onSubmit={(event: FormEvent) => { event.preventDefault(); void begin(other); }}>
        <label htmlFor="other-model" className="font-medium">Outro modelo do catálogo</label>
        <div className="mt-1.5 flex gap-3">
          <input id="other-model" required value={other} onChange={(event) => setOther(event.target.value)} spellCheck={false} autoComplete="off" aria-describedby="other-help" className="h-10 min-w-0 flex-1 rounded-md border border-line bg-perch px-3" />
          <Button type="submit" disabled={busy}>Baixar</Button>
        </div>
        <p id="other-help" className="mt-2 text-mist">Use o nome que aparece em ollama.com, por exemplo qwen3:30b.</p>
      </form>
    </section>
  );
}

function Progress({ download, installed, cancel }: { download: Download; installed: boolean; cancel: () => void }) {
  const { name, state, doneBytes, totalBytes, error } = download;
  if (state === "failed" && error) return <div className="mt-4"><p className="mb-2">{name}</p><ErrorNote error={error} /></div>;
  if (state === "done") return installed && <p role="status" className="mt-4">{name} foi baixado e aparece em Modelos instalados.</p>;
  if (state === "cancelled") return <p role="status" className="mt-4">O download de {name} foi cancelado. Se você baixar de novo, ele continua de onde parou.</p>;
  const complete = totalBytes > 0 && doneBytes >= totalBytes;
  return (
    <div className="mt-4 rounded-md bg-perch p-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p>{totalBytes === 0 ? `Preparando o download de ${name}…` : complete ? `Conferindo ${name}…` : `Baixando ${name}: ${gigabytes(doneBytes)} de ${gigabytes(totalBytes)}`}</p>
        <Button onClick={cancel}>Cancelar</Button>
      </div>
      <progress aria-label={`Download de ${name}`} className="mt-3 h-2 w-full accent-bone" max={totalBytes || 1} value={totalBytes ? doneBytes : undefined} />
      <p className="mt-2 text-mist">Se você fechar o aplicativo, o download para. Ao baixar de novo, ele continua.</p>
    </div>
  );
}
