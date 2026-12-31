import { useEffect, useRef, useState } from "react";
import { CloseDialog } from "./components/CloseDialog";
import { useEnvironment } from "./lib/useEnvironment";
import { useDownload } from "./lib/useDownload";
import { useEvaluations } from "./lib/useEvaluations";
import { useSetup } from "./lib/useSetup";
import { Analyze } from "./pages/Analyze";
import { Dashboard } from "./pages/Dashboard";
import { Models } from "./pages/Models";
import { SettingsPage } from "./pages/SettingsPage";
import { SystemPage } from "./pages/SystemPage";
import { SetupPage } from "./pages/SetupPage";
import { type PageId, pages } from "./pages/registry";

export function App() {
  const [page, setPage] = useState<PageId>("dashboard");
  const environment = useEnvironment();
  const evaluations = useEvaluations();
  const downloads = useDownload(environment.inference.check);
  const setup = useSetup(environment.verifyAll);
  const main = useRef<HTMLElement>(null);
  const first = useRef(true);
  const ready = environment.chain.every((link) => link.state === "ready");

  // Moving focus to the title tells keyboard and screen-reader users the page changed.
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    main.current?.scrollTo(0, 0);
    document.getElementById("page-title")?.focus();
  }, [page]);

  // On a new computer, and right after the restart, the assistant is what matters.
  const offered = useRef(false);
  useEffect(() => {
    if (offered.current || !setup.overview) return;
    offered.current = true;
    if (setup.overview.restartNeeded || setup.overview.steps.some(({ step, state }) => state !== "done" && state !== "unchecked" && step !== "sandbox")) setPage("setup");
  }, [setup.overview]);

  return (
    <div className="flex h-screen">
      <nav aria-label="Principal" className="flex w-56 shrink-0 flex-col overflow-y-auto bg-perch px-3 py-6">
        <p className="px-3 text-lg font-bold [font-stretch:125%]">Fresta Intelligence</p>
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
        {page === "analyze" && <Analyze ready={ready} settings={environment.inference.settings} openDashboard={() => setPage("dashboard")} />}
        {page === "models" && <Models environment={environment} downloads={downloads} evaluating={evaluations.live !== null} />}
        {page === "setup" && <SetupPage setup={setup} open={setPage} />}
        {page === "system" && <SystemPage environment={environment} setup={setup} open={setPage} />}
        {page === "settings" && <SettingsPage environment={environment} />}
      </main>
      {evaluations.wantsToClose && <CloseDialog installing={setup.running} />}
    </div>
  );
}
