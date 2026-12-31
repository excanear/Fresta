# 5. Um supervisor no Ubuntu é dono de cada avaliação

Data: 2026-12-30. **Substituída pela decisão 9:** o Fresta deixa de rodar avaliações; o Strix roda na própria CLI. O código foi removido em 31/12/2026. O que segue é histórico.

**Decisão:** um programa em Python (`crates/services/src/evaluations.py`) roda no Ubuntu, inicia o Strix, relata o progresso e garante o fim.

- **Parada:** `SIGINT`, 45 s de espera, `SIGTERM`, 10 s, `SIGKILL`. Depois remove só os contêineres com o rótulo desta avaliação.
- **Aplicativo encerrado à força:** a entrada do supervisor fecha, e ele para tudo do mesmo jeito. A avaliação aparece como interrompida.
- **Estado real:** o supervisor segura uma trava de arquivo, que o sistema solta se ele morrer. O `status` do Strix sozinho não serve, porque fica em `running` para sempre depois de um encerramento forçado.
- **Configuração isolada:** o Strix grava as variáveis recebidas em `~/.strix/cli-config.json`. Por isso ele roda com outra pasta pessoal, e a configuração do usuário não é lida nem alterada. As variáveis do terminal do usuário também não passam.
- **Pastas:** o Strix monta a pasta com permissão de escrita. O aplicativo entrega uma cópia, e recusa pastas do sistema, amplas demais ou com credenciais.
- **Dados:** ficam em `~/.local/share/fresta/evaluations/<id>/`, com a autorização registrada em `evaluation.json`. Não há banco próprio: os arquivos do Strix são a fonte.

**Consequência:** o histórico pertence à distribuição do WSL. Removê-la apaga o histórico.

**Não garantido:** o Strix recebe a ordem de testar só o alvo, mas nada bloqueia a rede do contêiner.
