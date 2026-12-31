import { useEffect, useRef, useState } from "react";
import { api } from "../lib/api";
import { Button } from "./ui";

export function CloseDialog() {
  const dialog = useRef<HTMLDialogElement>(null);
  const [closing, setClosing] = useState(false);
  useEffect(() => dialog.current?.showModal(), []);
  const stay = () => void api.answerClose(false);
  return (
    <dialog ref={dialog} aria-labelledby="close-title" onCancel={(event) => { event.preventDefault(); if (!closing) stay(); }} className="m-auto max-w-md rounded-lg border border-line bg-perch p-6 text-bone backdrop:bg-night/80">
      <h2 id="close-title">Pausar a instalação e fechar?</h2>
      <p className="mt-2 text-mist">Na próxima vez, o assistente continua de onde parou.</p>
      <p aria-live="polite" className="mt-2">{closing && "Fechando assim que a etapa atual terminar. Pode levar alguns minutos…"}</p>
      <div className="mt-5 flex flex-wrap justify-end gap-3">
        <Button disabled={closing} onClick={stay}>Continuar instalando</Button>
        <Button primary disabled={closing} onClick={() => { setClosing(true); void api.answerClose(true); }}>Pausar e fechar</Button>
      </div>
    </dialog>
  );
}
