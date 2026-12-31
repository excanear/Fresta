<p align="center">
  <img src="docs/imagens/capa.png" alt="Fresta Intelligence. O Strix instalado, configurado e aberto no seu Windows." width="100%">
</p>

<p align="center">
  <a href="https://github.com/excanear/Fresta/releases/latest"><img src="https://img.shields.io/github/v/release/excanear/Fresta?label=vers%C3%A3o&color=7cc4a0&labelColor=232e39" alt="Versão mais recente"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-a9b8c3?labelColor=232e39" alt="Windows 10 e 11, x64">
  <a href="LICENSE.txt"><img src="https://img.shields.io/badge/licen%C3%A7a-Apache%202.0-a9b8c3?labelColor=232e39" alt="Licença Apache 2.0"></a>
</p>

<p align="center">
  <a href="https://github.com/excanear/Fresta/releases/latest/download/Fresta-Intelligence-x64.msi"><b>Baixar para Windows</b></a>
  &nbsp;·&nbsp;
  <a href="docs/instalacao.md">Como instalar</a>
  &nbsp;·&nbsp;
  <a href="docs/README.md">Documentação</a>
</p>

O [Strix](https://github.com/usestrix/strix) é um agente de IA que faz testes de invasão em sites e código. Para rodá-lo no Windows, você precisaria montar WSL, Ubuntu, Docker e a conexão com a IA.

**O Fresta faz essa montagem, em português, e tem código aberto.** Você escolhe o alvo em uma tela, e o Strix abre pronto em uma janela de terminal.

> [!WARNING]
> **Use só em alvos seus ou com autorização.** O Strix executa ataques reais e pode alterar dados. O Fresta manda a IA testar só o alvo escolhido, mas isso é uma instrução, não um bloqueio de rede.

<p align="center">
  <img src="docs/imagens/dashboard.png" alt="Dashboard com Ubuntu, Docker, Strix e modelo de IA prontos" width="820">
</p>

## O que ele faz

1. **Instala** o WSL, o Ubuntu, o Docker Desktop, o Strix e a imagem de ferramentas que ele usa. Aproveita o que você já tem e, se a instalação parar no meio, continua de onde estava.
2. **Configura** a IA: um modelo do OpenRouter ou um modelo do Ollama nas suas máquinas.
3. **Abre** o Strix em um terminal separado, com alvo, profundidade, orientações e limite de gasto preenchidos.

A análise e o relatório são trabalho do Strix. O Fresta não altera o programa dele, e a análise continua mesmo se você fechar o Fresta.

## Comece em quatro passos

1. [Baixe o instalador](https://github.com/excanear/Fresta/releases/latest) e [confira o arquivo](docs/instalacao.md#2-confira-o-arquivo). Ele ainda não é assinado, então o Windows mostra um aviso.
2. Abra o Fresta e siga **Preparar este computador**. São cerca de 3 GB de download e um reinício.
3. Em **Modelos de IA**, escolha onde a IA roda.
4. Em **Analisar**, informe o alvo, confirme a autorização e clique em **Abrir no Strix**.

| Instalação guiada | Escolha do alvo |
|---|---|
| ![Assistente baixando o Docker Desktop](docs/imagens/instalando.png) | ![Tela Analisar com endereço, profundidade e autorização](docs/imagens/analisar.png) |

<sub>Telas do aplicativo com dados de exemplo.</sub>

## Requisitos

| | |
|---|---|
| Windows | 10 22H2 ou 11 23H2 ou mais novo, x64 |
| Processador | com virtualização ativada na BIOS ou UEFI |
| Memória | 8 GB com IA externa. Com IA neste computador, 16 GB já foi pouco para um modelo pequeno |
| Disco | cerca de 40 GB livres |
| IA | uma chave do OpenRouter ou um Ollama com modelo compatível |

## Qual IA escolher

| | OpenRouter pago | OpenRouter gratuito | Ollama |
|---|---|---|---|
| **Onde roda** | servidores externos | servidores externos | seu computador ou sua rede |
| **Os dados saem da sua rede?** | sim | sim, e podem ser usados para treino | não |
| **Custo** | por uso, com limite que você define | nenhum | nenhum |
| **Principal limite** | seu crédito | poucos pedidos por dia, que uma análise pode gastar antes do relatório | exige máquina forte, e modelos pequenos erram muito |

Para um computador comum, comece pelo OpenRouter pago com um limite baixo. O [guia de IA](docs/ia.md) explica cada opção.

## Segurança e privacidade

- Os componentes baixados são conferidos antes de serem instalados.
- A chave do OpenRouter fica no Gerenciador de Credenciais do Windows.
- Ao analisar uma pasta, o Strix trabalha em uma cópia. Seus arquivos não são alterados.
- A telemetria do Strix fica desligada.
- Com IA externa, o que o Strix lê do alvo sai do seu computador, inclusive segredos que ele encontrar.

Os detalhes, e o que o Fresta **não** protege, estão em [Segurança e privacidade](docs/seguranca.md).

## Estado do projeto

| Conferido na versão 1.0.0 | Ainda não testado |
|---|---|
| Instalação de todos os componentes em um Windows Server 2025 descartável | Instalação em um Windows 10 ou 11 recém-instalado, com o reinício |
| Abertura do Strix, com ambiente isolado e conexão com a IA (feita com uma IA simulada) | Uma análise completa até o relatório |
| Instalar, atualizar e remover o aplicativo | |

Testou em um desses cenários? [Conte como foi](https://github.com/excanear/Fresta/issues/new/choose).

## Documentação

| Guia | Para quê |
|---|---|
| [Instalação](docs/instalacao.md) | baixar, conferir, instalar e atualizar |
| [Usar o Fresta](docs/uso.md) | escolher o alvo, abrir o Strix e achar os resultados |
| [Escolher a IA](docs/ia.md) | OpenRouter, Ollama, custos e limites |
| [Solução de problemas](docs/solucao-de-problemas.md) | mensagens de erro e o que fazer |
| [Segurança e privacidade](docs/seguranca.md) | o que é protegido e o que não é |
| [Como funciona](docs/como-funciona.md) | componentes, versões e pastas |
| [Desinstalar](docs/desinstalar.md) | remover o Fresta e o que ele instalou |
| [Histórico de versões](CHANGELOG.md) | o que mudou |
| [Desenvolvimento](docs/desenvolvimento.md) | compilar, testar e entender o código |

## Ajuda

Abra uma [issue](https://github.com/excanear/Fresta/issues/new/choose) para problemas e sugestões. Ela é pública: não inclua chaves, endereços de alvos nem resultados. Para uma falha de segurança no Fresta, use o [canal privado](SECURITY.md).

## Contribuir

Correções, relatos de instalação e sugestões são bem-vindos. Leia [como contribuir](CONTRIBUTING.md) e, para compilar, o [guia de desenvolvimento](docs/desenvolvimento.md).

## Licença

[Apache 2.0](LICENSE.txt). Você pode usar, modificar e distribuir, inclusive em produtos comerciais, mantendo os avisos de licença. A licença não cede o nome nem a marca Fresta. As bibliotecas usadas têm licenças próprias, listadas em [`LICENCAS-DE-TERCEIROS.txt`](src-tauri/LICENCAS-DE-TERCEIROS.txt).

O instalador 1.0.0 foi gerado antes da abertura do código e ainda traz o texto da licença antiga. O código dele também está disponível aqui, sob a Apache 2.0.

O Fresta é um projeto independente, sem vínculo com os criadores do Strix, a Microsoft, a Canonical, a Docker, a Ollama ou o OpenRouter.
