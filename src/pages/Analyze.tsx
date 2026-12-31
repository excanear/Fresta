import { type FormEvent, useState } from "react";
import { Button, ErrorNote, Page } from "../components/ui";
import { type AppError, type Mode, type Settings, api, toAppError } from "../lib/api";
import { dollars } from "../lib/format";

const field = "mt-1.5 w-full rounded-md border border-line bg-perch px-3";
const choice = "flex cursor-pointer items-start gap-3 py-1.5";

const modeText: Record<Mode, { name: string; detail: string }> = {
  quick: { name: "Rápida", detail: "Procura as falhas mais prováveis e de maior impacto." },
  standard: { name: "Padrão", detail: "Equilibra cobertura e tempo." },
  deep: { name: "Profunda", detail: "Explora o alvo com vários agentes. Pode levar muitas horas em IA local." },
};

/** Collects the target and options, then opens Strix in its own terminal. */
export function Analyze({ ready, settings, openDashboard }: { ready: boolean; settings: Settings | null; openDashboard: () => void }) {
  const [folder, setFolder] = useState(false);
  const [path, setPath] = useState("");
  const [address, setAddress] = useState("");
  const [mode, setMode] = useState<Mode>("quick");
  const [instruction, setInstruction] = useState("");
  /** `null` until the person types, so the saved limit applies. */
  const [typedBudget, setBudget] = useState<string | null>(null);
  const [authorized, setAuthorized] = useState(false);
  const [busy, setBusy] = useState(false);
  const [opened, setOpened] = useState(false);
  const [error, setError] = useState<AppError | null>(null);

  const budget = typedBudget ?? String(settings?.budgetUsd ?? "");
  const target = (folder ? path : address).trim();
  const local = settings?.provider === "ollama";
  const free = !local && (settings?.externalModel?.endsWith(":free") ?? false);
  const paid = !local && !free;

  const pick = async () => {
    setError(null);
    try {
      const chosen = await api.chooseFolder();
      if (chosen) setPath(chosen);
    } catch (reason) {
      setError(toAppError(reason));
    }
  };

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await api.launchStrix({ kind: folder ? "folder" : "web", target, mode, notes: instruction.trim(), authorized, budgetUsd: paid && budget ? Number(budget) : null });
      setOpened(true);
    } catch (reason) {
      setError(toAppError(reason));
    } finally {
      setBusy(false);
    }
  };

  if (opened) {
    return (
      <Page title="O Strix abriu" intro="A análise roda em uma janela de terminal separada.">
        <p className="max-w-[65ch]">Acompanhe e aprove as ações do Strix por lá. Esta janela não controla a análise: pode fechá-la que o Strix continua. O relatório aparece no final, dentro do próprio Strix.</p>
        <Button primary className="mt-4" onClick={() => setOpened(false)}>Abrir outra análise</Button>
      </Page>
    );
  }

  return (
    <Page title="Analisar" intro="O Fresta prepara tudo e abre o Strix. A partir daí, você usa o Strix na janela que abrir.">
      {!ready && (
        <div className="border-l-4 border-amber bg-perch px-4 py-3">
          <p>O ambiente ainda não está pronto, então o Strix não pode abrir.</p>
          <Button className="mt-3" onClick={openDashboard}>Ver o que falta</Button>
        </div>
      )}
      <form onSubmit={(event) => void submit(event)} className="mt-2">
        <fieldset disabled={busy || !ready} className="space-y-8">
          <fieldset>
            <legend className="text-lg font-semibold">O que analisar</legend>
            <div className="mt-3">
              <label className={choice}><input type="radio" name="kind" className="mt-1 size-4 accent-bone" checked={!folder} onChange={() => setFolder(false)} />Um site ou aplicação web</label>
              <label className={choice}><input type="radio" name="kind" className="mt-1 size-4 accent-bone" checked={folder} onChange={() => setFolder(true)} />O código de uma pasta</label>
            </div>
            {folder ? (
              <div className="mt-3 max-w-xl">
                <Button onClick={() => void pick()}>Escolher pasta</Button>
                {path && <p className="mt-3 break-all">{path}</p>}
                <p className="mt-2 text-mist">O Strix trabalha em uma cópia, de até 2 GB. Seus arquivos não são alterados. A cópia fica no Ubuntu depois da análise.</p>
              </div>
            ) : (
              <div className="mt-3 max-w-xl">
                <label htmlFor="target" className="font-medium">Endereço</label>
                <input id="target" required value={address} onChange={(event) => setAddress(event.target.value)} spellCheck={false} autoComplete="off" placeholder="https://" className={`${field} h-10`} />
              </div>
            )}
          </fieldset>
          <fieldset>
            <legend className="text-lg font-semibold">Profundidade</legend>
            <div className="mt-3">
              {(Object.keys(modeText) as Mode[]).map((id) => (
                <label key={id} className={choice}>
                  <input type="radio" name="mode" className="mt-1 size-4 accent-bone" checked={mode === id} onChange={() => setMode(id)} />
                  <span>{modeText[id].name}<span className="block text-mist">{modeText[id].detail}</span></span>
                </label>
              ))}
            </div>
          </fieldset>
          <div className="max-w-xl">
            <label htmlFor="instruction" className="text-lg font-semibold">Orientações (opcional)</label>
            <textarea id="instruction" rows={4} maxLength={4000} value={instruction} onChange={(event) => setInstruction(event.target.value)} aria-describedby="instruction-help" className={`${field} resize-y py-2`} />
            <p id="instruction-help" className="mt-2 text-mist">Por exemplo, focar em certas falhas, credenciais de teste ou áreas que não devem ser tocadas.</p>
          </div>
          {paid && (
            <div className="max-w-xl">
              <label htmlFor="budget" className="text-lg font-semibold">Limite de gasto (opcional)</label>
              <div className="mt-1.5 flex items-center gap-2">
                <span>US$</span>
                <input id="budget" type="number" min={1} max={1000} step={1} value={budget} onChange={(event) => setBudget(event.target.value)} aria-describedby="budget-help" placeholder="sem limite" className="h-10 w-32 rounded-md border border-line bg-perch px-3 tabular-nums" />
              </div>
              <p id="budget-help" className="mt-2 text-mist">O Strix para ao chegar nesse valor. Em branco, não há limite definido pelo Fresta.</p>
            </div>
          )}
          <div className="max-w-[70ch] border-t border-line pt-6">
            <p>O Strix executa ataques reais contra o alvo e pode alterar dados. Ele recebe a ordem de testar só este alvo, mas o aplicativo não bloqueia o acesso dele à rede.</p>
            {local && <p className="mt-3">A IA é {settings?.model}, {settings?.isThisComputer ? "neste computador. O conteúdo do alvo não vai para uma IA externa" : `em ${settings?.endpoint}. O que o Strix ler do alvo será enviado a essa máquina`}. Modelos locais podem levar horas, e os pequenos erram com frequência.</p>}
            {!local && settings?.externalModel && <p className="mt-3">O que o Strix ler do alvo será enviado ao OpenRouter ({settings.externalModel}). {free ? "Como o modelo é gratuito, esses dados podem ser usados para treino. Analise só código público ou de teste." : `Limite de gasto: ${budget ? dollars(Number(budget)) : "sem limite"}.`}</p>}
            <label className={`${choice} mt-3 font-medium`}>
              <input type="checkbox" required className="mt-1 size-4 shrink-0 accent-bone" disabled={!target} checked={authorized} onChange={(event) => setAuthorized(event.target.checked)} />
              <span className="min-w-0 break-words">Sou responsável por {target || "este alvo"} ou tenho autorização para testá-lo.</span>
            </label>
          </div>
          <div className="flex items-center gap-4">
            <Button type="submit" primary disabled={busy || !ready || !target || !authorized}>{busy ? "Abrindo o Strix…" : "Abrir no Strix"}</Button>
            <p aria-live="polite" className="text-mist">{busy && local && "Carregando o modelo na memória. Pode levar vários minutos."}</p>
          </div>
        </fieldset>
      </form>
      {error && <div className="mt-6 max-w-xl"><ErrorNote error={error} /></div>}
    </Page>
  );
}
