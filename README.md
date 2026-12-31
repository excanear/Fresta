# Fresta Intelligence

Aplicativo para Windows que instala, configura e opera o agente de pentest [Strix](https://github.com/usestrix/strix) por uma interface gráfica. É uma camada sobre a instalação oficial, sem alterar o núcleo do Strix. Projeto independente, sem vínculo com os criadores do Strix.

**Estado:** instala as dependências, prepara o ambiente e roda avaliações. O assistente ainda não foi testado em um Windows limpo, e nenhuma avaliação foi feita com uma IA real.

O que já funciona:

- instalar WSL, Ubuntu, Docker Desktop, Ollama e Strix por um assistente que continua de onde parou;
- usar uma IA externa pelo OpenRouter, com chave própria e limite de gasto;
- escolher onde o Ollama roda (este computador ou outra máquina da sua rede) e testar a conexão;
- listar os modelos instalados e bloquear os que não conseguem executar o Strix;
- verificar Ubuntu, Docker, Strix e Ollama, e iniciar os que estiverem parados;
- ligar o Strix, no Ubuntu, ao Ollama do Windows sem abrir portas na rede;
- criar, acompanhar, parar e retomar avaliações de sites e de pastas de código, com histórico;
- ler falhas e relatórios, e exportar em Markdown, CSV, JSON e SARIF;
- baixar, testar e remover modelos do Ollama;
- mostrar os dados deste computador.

## Desenvolvimento

Requer Node 24, Rust estável (MSVC), Visual Studio Build Tools com C++ e WebView2.

```powershell
npm ci
npm run tauri dev                 # abre o aplicativo
npm test                          # testes da interface
cargo test --workspace            # testes em Rust (rode `npm run build` antes)
# testes reais do assistente: baixam arquivos e criam um Ubuntu próprio, que é apagado no fim
$env:STRIX_TEST_FOLDER = "$PWD\target\teste"; cargo test -p fresta-services real_ -- --ignored --nocapture
node scripts/notices.mjs          # refaz os avisos de licença; rode ao mudar dependências
npm run tauri build               # gera o MSI
```

## Estrutura

- `src/`: interface em React. Só chama os comandos listados em `src-tauri/build.rs`.
- `src-tauri/`: janela, permissões e comandos. Valida toda entrada. `fresta-admin` é o único programa que roda como administrador.
- `crates/core`: regras e tipos: endereço, modelo, erros e preferências.
- `crates/platform`: dados do Windows, programas instalados e execução de processos.
- `crates/services`: Docker, WSL, Strix, Ollama, OpenRouter e a ponte entre eles.
- `docs/decisions`: decisões de arquitetura e seus motivos.
- `docs/seguranca.md`: o que o aplicativo protege e o que não consegue garantir.
- `docs/lancamento.md`: teste em Windows limpo, assinatura e o que falta para publicar.
