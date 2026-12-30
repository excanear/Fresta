import { Chain } from "../components/Chain";
import { Button, Page } from "../components/ui";
import type { Live } from "../lib/api";
import { phaseText } from "../lib/evaluation";
import type { Environment } from "../lib/useEnvironment";
import type { View } from "./Evaluations";
import type { PageId } from "./registry";

export function Dashboard({ environment, live, open, openEvaluations }: { environment: Environment; live: Live | null; open: (page: PageId) => void; openEvaluations: (view: View) => void }) {
  const { chain } = environment;
  const title = chain.some((link) => link.state === "checking") ? "Verificando o ambiente"
    : chain.every((link) => link.state === "ready") ? "O ambiente está pronto"
    : "O ambiente precisa de atenção";
  return (
    <Page title={title} intro="O Strix só funciona com estes quatro componentes prontos.">
      {live ? (
        <section className="flex flex-wrap items-center justify-between gap-4 bg-perch px-5 py-4">
          <div className="min-w-0">
            <h2>Avaliação em andamento</h2>
            <p className="mt-1 break-words text-mist">{live.evaluation?.target ?? phaseText[live.phase]}</p>
          </div>
          <Button primary onClick={() => openEvaluations({ name: "detail", id: live.id })}>Acompanhar</Button>
        </section>
      ) : chain.every((link) => link.state === "ready") && <Button primary onClick={() => openEvaluations({ name: "new" })}>Nova avaliação</Button>}
      <Chain environment={environment} open={open} />
    </Page>
  );
}
