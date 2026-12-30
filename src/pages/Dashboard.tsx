import { Chain } from "../components/Chain";
import { Page } from "../components/ui";
import type { Environment } from "../lib/useEnvironment";
import type { PageId } from "./registry";

export function Dashboard({ environment, open }: { environment: Environment; open: (page: PageId) => void }) {
  const { chain } = environment;
  const title = chain.some((link) => link.state === "checking") ? "Verificando o ambiente"
    : chain.every((link) => link.state === "ready") ? "O ambiente está pronto"
    : "O ambiente precisa de atenção";
  return (
    <Page title={title} intro="O Strix só funciona com estes quatro componentes prontos. Esta versão prepara o ambiente, mas ainda não inicia avaliações.">
      <Chain environment={environment} open={open} />
    </Page>
  );
}
