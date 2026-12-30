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
      <h2 id="close-title">Parar a avaliação e fechar?</h2>
      <p className="mt-2 text-mist">A avaliação só continua com o aplicativo aberto. O progresso fica salvo, e normalmente dá para retomar depois.</p>
      <p aria-live="polite" className="mt-2">{closing && "Parando e salvando. Pode levar até um minuto…"}</p>
      <div className="mt-5 flex flex-wrap justify-end gap-3">
        <Button disabled={closing} onClick={stay}>Continuar avaliando</Button>
        <Button primary disabled={closing} onClick={() => { setClosing(true); void api.answerClose(true); }}>Parar e fechar</Button>
      </div>
    </dialog>
  );
}
