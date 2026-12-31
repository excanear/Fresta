# Fresta Intelligence

Aplicativo para Windows que instala, configura e abre o [Strix](https://github.com/usestrix/strix), um agente de IA que faz testes de invasão em sites e código. Você escolhe o alvo em uma tela em português, e o Strix abre pronto em uma janela de terminal.

O Fresta não altera o Strix. É um projeto independente, sem vínculo com os criadores dele.

> **Use só em alvos seus ou com autorização.** O Strix executa ataques reais e pode alterar dados. O Fresta manda a IA testar só o alvo escolhido, mas isso é uma instrução, não um bloqueio de rede.

## Estado do projeto

**Versão 1.0.** O Fresta instala os requisitos, configura a IA e abre o Strix. A análise e o relatório são trabalho do Strix e dependem da IA escolhida.

- **Conferido:** a instalação de todos os componentes em um Windows Server 2025 descartável, e a abertura do Strix com o ambiente isolado e a IA conectados.
- **Ainda não testado:** o assistente em um Windows 10 ou 11 recém-instalado, incluindo o reinício, e uma análise completa até o relatório.

Baixe a versão mais recente em [Lançamentos](https://github.com/excanear/Fresta/releases).

## O que ele faz

1. **Instala** o que o Strix precisa: WSL, Ubuntu, Docker Desktop, o próprio Strix e a imagem do sandbox. O Ollama só entra se a IA for rodar neste computador. Se a instalação parar no meio, continua de onde estava.
2. **Configura** a IA, no OpenRouter ou no Ollama.
3. **Confere** se cada componente está pronto e inicia o que estiver parado.
4. **Abre** o Strix em um terminal separado, com alvo, profundidade, orientações e limite de gasto já preenchidos.

Dali em diante, a análise é conduzida pelo Strix, no terminal dele. Ela continua mesmo se você fechar o Fresta.

## Instalação

1. Faça um ponto de restauração. O assistente instala o WSL, o Ubuntu e o Docker Desktop, e reinicia o computador.
2. Baixe `Fresta-Intelligence-x64.msi` e `SHA256SUMS.txt`.
3. Confira o arquivo no PowerShell com `Get-FileHash Fresta-Intelligence-x64.msi`. O resultado deve ser igual ao de `SHA256SUMS.txt`.
4. Abra o MSI. Ele ainda não é assinado, então o Windows mostra "fornecedor desconhecido".

## Requisitos

- Windows 10 22H2 ou Windows 11 23H2 ou mais novo, x64, com virtualização ativada
- 8 GB de memória ou mais, com IA externa. Com IA neste computador, 16 GB já foi pouco para um modelo pequeno
- cerca de 40 GB livres
- uma chave do OpenRouter ou um Ollama com um modelo compatível

## Escolha da IA

| | OpenRouter, pago | OpenRouter, gratuito | Ollama |
|---|---|---|---|
| Onde roda | servidores externos | servidores externos | seu computador ou outro da sua rede |
| Os dados saem da sua rede? | sim | sim, e podem ser usados para treino | não |
| Custo | por uso, com limite sugerido de US$ 5 por análise | nenhum | nenhum, mas exige máquina forte |
| Limitação | depende do seu crédito | limite diário de pedidos, que uma análise pode gastar em minutos | lento, e modelos pequenos erram muito |

No Ollama, o modelo precisa usar ferramentas e aceitar pelo menos 96 mil tokens de contexto. O Fresta bloqueia os que não atendem. Modelos com menos de 30 bilhões de parâmetros funcionam, mas erram com frequência. Baixe os modelos pelo próprio Ollama.

## Como usar

1. Siga o assistente **Preparar este computador**, que abre sozinho se faltar algo.
2. Em **Modelos de IA**, escolha onde a IA roda e qual modelo usar.
3. Em **Analisar**, informe um site ou uma pasta de código e a profundidade.
4. Confirme que você tem autorização e clique em **Abrir no Strix**.
5. Acompanhe pelo terminal. No fim, ele mostra a pasta dos resultados.

Ao analisar uma pasta, o Strix trabalha em uma cópia, de até 2 GB. Seus arquivos não são alterados.

Um resultado sem falhas não prova que o alvo é seguro.

## Segurança e privacidade

- A chave do OpenRouter fica no Gerenciador de Credenciais do Windows. Durante a análise, o Strix grava uma cópia no Ubuntu, que o Fresta apaga a cada segundo e no fim.
- Nenhuma porta é aberta na rede para ligar o Strix ao Ollama deste computador.
- Os downloads são conferidos antes de serem executados.
- Pastas do sistema, amplas demais ou com credenciais são recusadas.
- A telemetria do Strix fica desligada.
- Com IA externa, os dados do alvo saem do seu computador: código, respostas do site, segredos encontrados e falhas.
- A cópia da pasta analisada e os resultados ficam no Ubuntu, sem criptografia própria, até você apagá-los.
- O escopo é uma instrução à IA. Nada impede tecnicamente que ela acesse outros endereços. Prefira ambientes de teste.

## Problemas e sugestões

Abra uma [issue](https://github.com/excanear/Fresta/issues). Ela é pública, então não inclua chaves, endereços de alvos nem resultados de análises.

## Licença

Proprietária: você pode usar o aplicativo sem custo, mas não redistribuir, modificar nem vender. Veja [`LICENSE.txt`](LICENSE.txt). Os avisos das bibliotecas usadas vão junto com o aplicativo, em `LICENCAS-DE-TERCEIROS.txt`.
