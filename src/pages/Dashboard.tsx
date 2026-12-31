import { Chain } from "../components/Chain";
import { Button, Page } from "../components/ui";
import type { Environment } from "../lib/useEnvironment";
import type { PageId } from "./registry";

export function Dashboard({ environment, open }: { environment: Environment; open: (page: PageId) => void }) {
  const { chain } = environment;
  const ready = chain.every((link) => link.state === "ready");
  const title = chain.some((link) => link.state === "checking") ? "Verificando o ambiente"
    : ready ? "Tudo pronto para analisar"
    : "O ambiente precisa de atenção";
  return (
    <Page title={title} intro="O Fresta prepara os componentes e abre o Strix para você.">
      {ready && <Button primary onClick={() => open("analyze")}>Nova análise</Button>}
      <Chain environment={environment} open={open} />
    </Page>
  );
}
