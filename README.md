# Fresta Intelligence

Aplicativo para Windows que instala, configura e abre o [Strix](https://github.com/usestrix/strix), um agente de IA que faz testes de invasão em sites e código. Você escolhe o alvo em uma tela em português, e o Strix abre pronto em uma janela de terminal.

O Fresta não altera o Strix. É um projeto independente, sem vínculo com os criadores dele.

> **Use só em alvos seus ou com autorização.** O Strix executa ataques reais e pode alterar dados. O Fresta manda a IA testar só o alvo escolhido, mas isso é uma instrução, não um bloqueio de rede.

## Estado do projeto

**Versão 1.0.** O Fresta instala os requisitos, configura a IA e abre o Strix. A análise e o relatório são trabalho do Strix e dependem da IA escolhida.

- **Conferido:** a instalação de todos os componentes em um Windows Server 2025 descartável, e a abertura do Strix com o ambiente isolado e a IA conectados.
- **Ainda não testado:** o assistente em um Windows 10 ou 11 recém-instalado, incluindo o reinício, e uma análise completa até o relatório.

A lista completa está em [O que falta](#o-que-falta).

## O que ele faz

1. **Instala** o que o Strix precisa: WSL, Ubuntu, Docker Desktop, o próprio Strix e a imagem do sandbox. O Ollama só entra se a IA for rodar neste computador. Se a instalação parar no meio, continua de onde estava.
2. **Configura** a IA, no OpenRouter ou no Ollama.
3. **Confere** se cada componente está pronto e inicia o que estiver parado.
4. **Abre** o Strix em um terminal separado, com alvo, profundidade, orientações e limite de gasto já preenchidos.

Dali em diante, a análise é conduzida pelo Strix, no terminal dele. Ela continua mesmo se você fechar o Fresta.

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

As garantias e os limites estão em [`docs/seguranca.md`](docs/seguranca.md).

## O que falta

**Para confiar no aplicativo**
- [ ] Análise real concluída pelo Fresta, com o OpenRouter
- [ ] Análise real com um modelo local capaz
- [ ] Instalação completa em Windows 10 e 11 limpos

**Para publicar**
- [ ] Certificado de assinatura, para o Windows não mostrar "fornecedor desconhecido"
- [ ] Revisão de segurança externa, recomendada antes de vender ou distribuir amplamente

**Melhorias possíveis**
- [ ] Baixar modelos do Ollama pelo aplicativo

O roteiro de teste está em [`docs/lancamento.md`](docs/lancamento.md).

## Desenvolvimento

Requer Node 24, Rust estável (MSVC), Visual Studio Build Tools com C++ e WebView2.

```powershell
npm ci
npm run tauri dev         # abre o aplicativo
npm run tauri build       # gera o MSI
npm run build             # interface; necessário antes dos testes em Rust
npm test                  # testes da interface
cargo test --workspace    # testes em Rust
node scripts/notices.mjs  # refaz os avisos de licença; rode ao mudar dependências
```

Os testes reais do instalador ficam desligados, porque baixam arquivos grandes. Eles criam um Ubuntu próprio, apagado no fim:

```powershell
$env:STRIX_TEST_FOLDER = "$PWD\target\teste"
cargo test -p fresta-services real_ -- --ignored --nocapture
```

### Estrutura

| Pasta | Conteúdo |
|---|---|
| `src/` | interface em React |
| `src-tauri/` | janela, permissões e comandos. `fresta-admin` é o único programa que roda como administrador |
| `crates/core` | regras e tipos: alvo, endereço, modelo e preferências |
| `crates/platform` | dados do Windows, credenciais e execução de programas |
| `crates/services` | instalador, Docker, WSL, Strix, Ollama, OpenRouter e a abertura do terminal |
| `docs/decisions` | decisões de arquitetura e seus motivos |

Todo comando novo precisa estar em `src-tauri/build.rs` e em `src-tauri/capabilities/main.json`. Um teste confere.

## Licença

Proprietária: você pode usar o aplicativo sem custo, mas não redistribuir, modificar nem vender. Veja [`LICENSE.txt`](LICENSE.txt). Os avisos das bibliotecas usadas estão em [`src-tauri/LICENCAS-DE-TERCEIROS.txt`](src-tauri/LICENCAS-DE-TERCEIROS.txt).
