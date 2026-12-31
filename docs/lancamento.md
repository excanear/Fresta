# Lançamento

## Situação

| Item | Situação |
|---|---|
| Revisão de segurança | feita, ver `seguranca.md` |
| Avisos de licença | feitos, vão dentro do MSI |
| Teste em Windows 10 e 11 limpos | **falta** |
| Avaliação com uma IA real | **falta**: pode ser com o Ollama, em uma máquina que rode 96 mil de contexto, ou com uma chave do OpenRouter |
| Certificado de assinatura | **falta**: precisa ser comprado em nome do responsável |
| Licença do próprio Fresta Intelligence | **falta decidir** |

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
