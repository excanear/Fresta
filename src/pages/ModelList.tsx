import { useEffect, useRef, useState } from "react";
import { Button, ErrorNote } from "../components/ui";
import { type AppError, type Assessment, type Trial, api, toAppError } from "../lib/api";
import { contextSize, gigabytes, parameterCount } from "../lib/format";
import { trialText } from "../lib/models";

interface Props {
  models: Assessment[];
  chosen: string | null;
  evaluating: boolean;
  select: (name: string) => Promise<void>;
  remove: (name: string) => Promise<void>;
}

export function ModelList({ models, chosen, evaluating, select, remove }: Props) {
  const [pending, setPending] = useState<{ name: string; text: string } | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [trials, setTrials] = useState<Record<string, Trial>>({});
  const [removing, setRemoving] = useState<Assessment | null>(null);
  useEffect(() => setError(null), [models]);
  const run = async (name: string, text: string, work: () => Promise<void>) => {
    setPending({ name, text });
    setError(null);
    try {
      await work();
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setPending(null);
    }
  };
  const test = (name: string) => run(name, "Abrindo o modelo e fazendo um pedido real. Pode levar vários minutos…", async () => {
    const trial = await api.tryModel(name);
    setTrials((all) => ({ ...all, [name]: trial }));
  });
  return (
    <section>
      <h2>Modelos instalados</h2>
      {models.length === 0 && <p className="mt-3 max-w-[65ch] text-mist">Este Ollama não tem modelos. O Strix precisa de um modelo que use ferramentas e aceite pelo menos 96 mil tokens de contexto.</p>}
      {evaluating && models.length > 0 && <p className="mt-3 text-mist">Durante uma avaliação não é possível testar nem remover modelos.</p>}
      {error && <div className="mt-4"><ErrorNote error={error} /></div>}
      <ul className="mt-3 divide-y divide-line">
        {models.map((item) => {
          const { model, usable, blockers, warnings } = item;
          const trial = trials[model.name];
          return (
            <li key={model.name} className="py-5">
              <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
                <h3 className="min-w-0 break-words font-semibold">{model.name}</h3>
                {!usable ? <p className="font-medium text-amber">Não serve para o Strix</p> : model.name === chosen && <p className="font-medium text-sage">Em uso</p>}
              </div>
              <p className="mt-1 text-mist">Contexto: {contextSize(model.contextTokens)}. Parâmetros: {parameterCount(model.parameters)}. Tamanho: {gigabytes(model.sizeBytes)}.</p>
              {(usable ? warnings : blockers).map((text) => <p key={text} className="mt-2 max-w-[65ch]">{text}</p>)}
              {trial && <div className="mt-3"><p className="font-medium">Resultado do teste, com {contextSize(trial.contextTokens)} de contexto</p><ul className="mt-1 list-disc space-y-1 pl-6">{trialText(trial).map((text) => <li key={text}>{text}</li>)}</ul></div>}
              <div className="mt-4 flex flex-wrap items-center gap-3">
                {usable && model.name !== chosen && <Button disabled={pending !== null} onClick={() => void run(model.name, "Conferindo o modelo…", () => select(model.name))}>Usar este modelo</Button>}
                {usable && <Button disabled={pending !== null || evaluating} onClick={() => void test(model.name)}>Testar</Button>}
                <Button disabled={pending !== null || evaluating} onClick={() => setRemoving(item)}>Remover</Button>
                <p aria-live="polite" className="text-mist">{pending?.name === model.name && pending.text}</p>
              </div>
            </li>
          );
        })}
      </ul>
      {removing && <RemoveDialog item={removing} inUse={removing.model.name === chosen} close={() => setRemoving(null)} confirm={() => { const { name } = removing.model; setRemoving(null); void run(name, "Removendo…", () => remove(name)); }} />}
    </section>
  );
}

function RemoveDialog({ item, inUse, close, confirm }: { item: Assessment; inUse: boolean; close: () => void; confirm: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => dialog.current?.showModal(), []);
  return (
    <dialog ref={dialog} aria-labelledby="remove-title" onCancel={(event) => { event.preventDefault(); close(); }} className="m-auto max-w-md rounded-lg border border-line bg-perch p-6 text-bone backdrop:bg-night/80">
      <h2 id="remove-title" className="break-words">Remover {item.model.name}?</h2>
      <p className="mt-2 text-mist">Ele sai do Ollama e deixa de funcionar também em outros programas que o usam. Para ter o modelo de novo, será preciso baixar {gigabytes(item.model.sizeBytes)}.{inUse && " Este é o modelo em uso no Fresta Intelligence."}</p>
      <div className="mt-5 flex flex-wrap justify-end gap-3">
        <Button autoFocus onClick={close}>Manter</Button>
        <Button primary onClick={confirm}>Remover modelo</Button>
      </div>
    </dialog>
  );
}
