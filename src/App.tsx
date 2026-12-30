import { useEffect, useRef, useState } from "react";
import { Page } from "./components/ui";
import { useEnvironment } from "./lib/useEnvironment";
import { Dashboard } from "./pages/Dashboard";
import { Models } from "./pages/Models";
import { SettingsPage } from "./pages/SettingsPage";
import { SystemPage } from "./pages/SystemPage";
import { type PageId, pages, upcoming } from "./pages/registry";

export function App() {
  const [page, setPage] = useState<PageId>("dashboard");
  const environment = useEnvironment();
  const main = useRef<HTMLElement>(null);
  const first = useRef(true);

  // Moving focus to the title tells keyboard and screen-reader users the page changed.
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    main.current?.scrollTo(0, 0);
    document.getElementById("page-title")?.focus();
  }, [page]);

  return (
    <div className="flex h-screen">
      <nav aria-label="Principal" className="flex w-56 shrink-0 flex-col overflow-y-auto bg-perch px-3 py-6">
        <p className="px-3 text-lg font-bold [font-stretch:125%]">Strix Desktop</p>
        <ul className="mt-6 space-y-0.5">
          {pages.map(({ id, name }) => (
            <li key={id}>
              <button type="button" aria-current={page === id ? "page" : undefined} onClick={() => setPage(id)} className="h-10 w-full rounded-md px-3 text-left text-mist transition-colors hover:bg-raised hover:text-bone aria-[current]:bg-raised aria-[current]:font-semibold aria-[current]:text-bone">{name}</button>
            </li>
          ))}
        </ul>
      </nav>
      <main ref={main} className="min-w-0 flex-1 overflow-y-auto">
        {page === "dashboard" && <Dashboard environment={environment} open={setPage} />}
        {page === "models" && <Models environment={environment} />}
        {page === "system" && <SystemPage environment={environment} open={setPage} />}
        {page === "settings" && <SettingsPage environment={environment} />}
        {upcoming[page] && (
          <Page title={pages.find(({ id }) => id === page)?.name ?? ""}>
            <div>
              <h2>Ainda não disponível nesta versão</h2>
              <p className="mt-2 max-w-[65ch] text-mist">{upcoming[page]}</p>
            </div>
          </Page>
        )}
      </main>
    </div>
  );
}
