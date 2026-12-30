# 1. O Strix roda no Ubuntu do WSL

Data: 2026-12-30. Medido com o Strix 1.8.1.

**Decisão:** executar o binário oficial para Linux dentro do WSL, com o sandbox no Docker Desktop.

**Motivo:** no binário para Windows, a saída dos comandos sem TTY no sandbox se perde ([#1808](https://github.com/usestrix/strix/issues/1808)). O mesmo roteiro no Ubuntu devolveu a saída em todos os comandos e levou 28 s, contra 84 s.

**Consequências**
- Iniciar com `STRIX_RUN_ID`; sem ele, o contêiner não recebe o rótulo `strix-run-id` e não dá para limpá-lo com segurança.
- Parar com `SIGINT`. Depois de um encerramento forçado, `run.json` continua em `running` e precisa ser reconciliado.
- `.state/agents.json` e `.state/agents.db` são formatos internos: ler por um adaptador que considere a versão.
- Reavaliar o Windows nativo quando a #1808 for corrigida.
