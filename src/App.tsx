import { useEffect, useRef, useState } from "react";
import { CloseDialog } from "./components/CloseDialog";
import { useEnvironment } from "./lib/useEnvironment";
import { useDownload } from "./lib/useDownload";
import { useEvaluations } from "./lib/useEvaluations";
import { useSetup } from "./lib/useSetup";
import { Dashboard } from "./pages/Dashboard";
import { EvaluationsPage, type View } from "./pages/Evaluations";
import { type FindingRef, FindingsPage } from "./pages/Findings";
import { Models } from "./pages/Models";
import { ReportsPage } from "./pages/Reports";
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
  const [view, setView] = useState<View>({ name: "list" });
  const [finding, setFinding] = useState<FindingRef | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const openEvaluations = (next: View) => {
    setView(next);
    setPage("scans");
  };
  const openFinding = (next: FindingRef | null) => {
    setFinding(next);
    setPage("findings");
  };
  const openReport = (next: string | null) => {
    setReport(next);
    setPage("reports");
  };
  /** The menu always opens a section at its start. */
  const openPage = (id: PageId) => {
    setView({ name: "list" });
    setFinding(null);
    setReport(null);
    setPage(id);
  };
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
  }, [page, view, finding, report]);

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
              <button type="button" aria-current={page === id ? "page" : undefined} onClick={() => openPage(id)} className="h-10 w-full rounded-md px-3 text-left text-mist transition-colors hover:bg-raised hover:text-bone aria-[current]:bg-raised aria-[current]:font-semibold aria-[current]:text-bone">{name}</button>
            </li>
          ))}
        </ul>
      </nav>
      <main ref={main} className="min-w-0 flex-1 overflow-y-auto">
        {page === "dashboard" && <Dashboard environment={environment} live={evaluations.live} open={setPage} openEvaluations={openEvaluations} />}
        {page === "scans" && <EvaluationsPage evaluations={evaluations} ready={environment.chain.every((link) => link.state === "ready")} settings={environment.inference.settings} view={view} setView={setView} openFinding={openFinding} openReport={openReport} openDashboard={() => setPage("dashboard")} />}
        {page === "models" && <Models environment={environment} downloads={downloads} evaluating={evaluations.live !== null} />}
        {page === "findings" && <FindingsPage evaluations={evaluations} chosen={finding} open={openFinding} openReport={openReport} />}
        {page === "reports" && <ReportsPage evaluations={evaluations} chosen={report} open={openReport} openFinding={openFinding} />}
        {page === "setup" && <SetupPage setup={setup} open={setPage} />}
        {page === "system" && <SystemPage environment={environment} setup={setup} open={setPage} />}
        {page === "settings" && <SettingsPage environment={environment} />}
      </main>
      {evaluations.wantsToClose && <CloseDialog installing={setup.running} />}
    </div>
  );
}
