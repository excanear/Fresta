import { useCallback, useEffect, useRef, useState } from "react";
import { type Check, type Provider, api, toAppError } from "./api";
import { type ChainLink, type LinkAction, type Part, aiLink, externalLink, partLink } from "./chain";
import { useExternal } from "./useExternal";
import { useInference } from "./useInference";

type PartName = "ubuntu" | "docker" | "strix" | "path";

const waiting: Part = { check: null, busy: null, error: null };

/** Verifies every component, starting the stopped ones when the user allows it. */
export function useEnvironment() {
  const inference = useInference();
  const { check: checkInference, setSettings } = inference;
  const external = useExternal();
  const { check: checkExternal } = external;
  const [parts, setParts] = useState<Record<PartName, Part>>({ ubuntu: waiting, docker: waiting, strix: waiting, path: waiting });
  const [verifying, setVerifying] = useState(false);
  const running = useRef(false);

  const set = useCallback((name: PartName, change: Partial<Part>) => setParts((all) => ({ ...all, [name]: { ...all[name], ...change } })), []);

  const verify = useCallback(async (name: PartName, busy: string, request: () => Promise<Check>): Promise<Check | null> => {
    set(name, { busy, error: null });
    try {
      const check = await request();
      set(name, { check, busy: null });
      return check;
    } catch (error) {
      set(name, { check: null, error: toAppError(error), busy: null });
      return null;
    }
  }, [set]);

  /** Resolves to whether the service is running. */
  const start = useCallback(async (name: PartName, busy: string, request: () => Promise<void>): Promise<boolean> => {
    set(name, { busy, error: null });
    try {
      await request();
      return true;
    } catch (error) {
      set(name, { error: toAppError(error), busy: null });
      return false;
    }
  }, [set]);

  const verifyDocker = useCallback(async (startIt: boolean) => {
    const read = () => verify("docker", "Verificando o Docker…", api.checkDocker);
    const check = await read();
    if (startIt && check?.action === "start_docker" && (await start("docker", "Iniciando o Docker. Pode levar alguns minutos…", api.startDocker))) await read();
  }, [start, verify]);

  const verifyAi = useCallback(async (startIt: boolean, address?: string) => {
    const settings = await checkInference(address);
    if (settings === null) return;
    if (settings.provider === "openrouter") {
      await Promise.all([checkExternal(), verify("path", "Verificando a ligação entre o Ubuntu e o OpenRouter…", api.checkAiPath)]);
      return;
    }
    const read = () => verify("path", "Verificando a ligação entre o Ubuntu e o Ollama…", api.checkAiPath);
    const check = await read();
    if (startIt && check?.action === "start_ollama" && (await start("path", "Iniciando o Ollama…", api.startOllama))) {
      await checkInference();
      await read();
    }
  }, [checkExternal, checkInference, start, verify]);

  /** One round at a time; a second request while one runs is ignored. */
  const exclusive = useCallback(async (work: () => Promise<unknown>) => {
    if (running.current) return;
    running.current = true;
    setVerifying(true);
    try {
      await work();
    } finally {
      running.current = false;
      setVerifying(false);
    }
  }, []);

  const verifyAll = useCallback((startThem: boolean) => exclusive(async () => {
    // Booting WSL first keeps the others from each waiting on it.
    await verify("ubuntu", "Abrindo o Ubuntu…", api.checkUbuntu);
    await Promise.all([
      verifyDocker(startThem),
      verify("strix", "Verificando a versão do Strix…", api.checkStrix),
      verifyAi(startThem),
    ]);
  }), [exclusive, verify, verifyAi, verifyDocker]);

  useEffect(() => {
    void api.getSettings().then(
      (settings) => {
        setSettings(settings);
        return verifyAll(settings.autoStart);
      },
      () => verifyAll(false),
    );
  }, [setSettings, verifyAll]);

  const act = useCallback((action: LinkAction) => {
    if (action === "start_docker") void exclusive(() => verifyDocker(true));
    if (action === "start_ollama") void exclusive(() => verifyAi(true));
  }, [exclusive, verifyAi, verifyDocker]);

  const chooseDistribution = useCallback(async (name: string) => {
    setSettings(await api.chooseDistribution(name));
    await verifyAll(false);
  }, [setSettings, verifyAll]);

  const setAutoStart = useCallback(async (enabled: boolean) => setSettings(await api.setAutoStart(enabled)), [setSettings]);
  const setMachine = useCallback((address?: string) => exclusive(() => verifyAi(false, address)), [exclusive, verifyAi]);

  const verifyAiAgain = useCallback(() => exclusive(() => verifyAi(false)), [exclusive, verifyAi]);
  const chooseProvider = useCallback(async (provider: Provider, accepts: boolean) => {
    setSettings(await api.chooseProvider(provider, accepts));
    await verifyAiAgain();
  }, [setSettings, verifyAiAgain]);

  const { settings } = inference;
  const chain: ChainLink[] = [
    partLink("Ubuntu no WSL", parts.ubuntu),
    partLink("Docker", parts.docker),
    partLink("Strix", parts.strix),
    settings?.provider === "openrouter" ? externalLink(settings, external, parts.path) : aiLink(inference, parts.path),
  ];

  return { settings, setSettings, inference, external, chain, verifying, verifyAll: () => verifyAll(false), act, chooseDistribution, setAutoStart, setMachine, chooseProvider, verifyAiAgain };
}

export type Environment = ReturnType<typeof useEnvironment>;
