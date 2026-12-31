# Lançamento

## Situação

| Item | Situação |
|---|---|
| Revisão de segurança | feita, ver `seguranca.md` |
| Avisos de licença | feitos, vão dentro do MSI |
| Instalar e remover o MSI | conferido em cada lançamento, em um Windows do GitHub |
| Instalar todos os componentes | conferido pelo fluxo **Clean Windows** em um Windows Server 2025 do GitHub, sem o reinício e com o recurso do Windows já ativado |
| Teste em Windows 10 e 11 limpos | **falta** |
| Abrir o Strix pela ponte da beta 2 | conferido em 31/12/2026 com o Strix real e uma IA simulada: cópia, sandbox e chamadas à IA |
| Análise com uma IA real | o Strix abriu pelo aplicativo em 31/12/2026, com IA local, mas nenhum pedido terminou. **Falta** uma análise completa |
| Certificado de assinatura | **falta**: precisa ser comprado em nome do responsável |

## Teste em um Windows limpo
Use um computador x64 com Windows 10 22H2 ou Windows 11 23H2 ou mais novo, 8 GB de memória ou mais, 40 GB livres e sem WSL, Docker ou Ollama. Faça um ponto de restauração antes.

1. Copie o MSI e abra-o. Sem assinatura, o Windows mostra "fornecedor desconhecido".
2. Abra o Fresta Intelligence pelo Menu Iniciar. Ele deve abrir em "Preparar este computador".
3. Aceite a licença do Docker e clique em Instalar.
4. Durante o download, clique em Pausar e depois em Continuar. O download não pode recomeçar do zero.
5. Na pergunta de administrador, escolha Não. Deve aparecer uma explicação. Clique em Continuar e escolha Sim.
6. Clique em Reiniciar agora. Depois de entrar no Windows, o aplicativo deve abrir sozinho.
7. Clique em Instalar de novo e espere o fim. O título deve virar "Tudo instalado".
8. Em Modelos de IA, configure o OpenRouter ou teste um modelo do Ollama. Depois abra o Strix em Analisar.
9. Em Configurações, apague o Ubuntu criado pelo aplicativo.
10. Desinstale o Fresta Intelligence pelas Configurações do Windows. O atalho e a pasta em Arquivos de Programas devem sumir.

Se algo falhar, anote o número do passo e a mensagem, e tire uma foto da tela.

Depois de desinstalar, ficam as preferências em `%APPDATA%\br.frestaintelligence.windows` e o cache em `%LOCALAPPDATA%\br.frestaintelligence.windows`.

## Publicar uma versão
O código fica neste repositório privado. O público, `excanear/Fresta`, tem só o instalador e a documentação de `publico/`.

1. Mude a versão em `Cargo.toml` e `package.json`, e revise `publico/`.
2. Rode o fluxo **Installer** no GitHub. Ele compila o MSI, instala, abre e remove o aplicativo em um Windows do GitHub.
3. Baixe o resultado, confira a soma SHA-256 e publique os dois arquivos em um lançamento de `excanear/Fresta`, com `publico/notas-da-versao.md`.
4. Atualize `publico/CHANGELOG.md` e os guias em `publico/docs`, inclusive as versões em `como-funciona.md`. Copie tudo de `publico/`, menos `notas-da-versao.md`, e o `LICENSE.txt` para `excanear/Fresta`. Use o e-mail anônimo do GitHub nos commits de lá.
