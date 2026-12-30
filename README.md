# Strix Desktop

Aplicativo para Windows que instala, configura e opera o agente de pentest [Strix](https://github.com/usestrix/strix) por uma interface gráfica. É uma camada sobre a instalação oficial, sem alterar o núcleo do Strix.

**Estado:** prepara o ambiente e roda avaliações. Ainda não instala dependências, e nenhuma avaliação foi feita com uma IA real.

O que já funciona:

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
npm run tauri build               # gera o MSI
```

## Estrutura

- `src/`: interface em React. Só chama os comandos listados em `src-tauri/build.rs`.
- `src-tauri/`: janela, permissões e comandos. Valida toda entrada.
- `crates/core`: regras e tipos: endereço, modelo, erros e preferências.
- `crates/platform`: dados do Windows, programas instalados e execução de processos.
- `crates/services`: Docker, WSL, Strix, Ollama e a ponte entre eles.
- `docs/decisions`: decisões de arquitetura e seus motivos.
