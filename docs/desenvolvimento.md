# Desenvolvimento

[← Documentação](README.md)

O Fresta usa Tauri 2, com interface em React e o restante em Rust.

## Preparar

Requer Windows x64, Node 24, Rust estável (MSVC), Visual Studio Build Tools com C++ e WebView2.

```powershell
git clone https://github.com/excanear/Fresta.git
cd Fresta
npm ci
npm run tauri dev
```

## Comandos

| Comando | Para quê |
|---|---|
| `npm run tauri dev` | abrir o aplicativo em desenvolvimento |
| `npm run tauri build` | gerar o MSI |
| `npm run build` | compilar a interface; necessário antes dos testes em Rust |
| `npm test` | testar a interface |
| `cargo test --workspace` | testar o Rust |
| `node scripts/notices.mjs` | refazer os avisos de licença; rode ao mudar dependências |

## Testes que instalam de verdade

Alguns testes ficam desligados, porque baixam arquivos grandes. Estes criam um Ubuntu próprio, apagado no fim:

```powershell
$env:STRIX_TEST_FOLDER = "$PWD\target\teste"
cargo test -p fresta-services real_ -- --ignored --nocapture
```

> [!CAUTION]
> Não rode `whole_assistant_on_a_disposable_windows` no seu computador. Ele instala todos os componentes. Use o fluxo **Clean Windows** do GitHub, que roda em uma máquina descartável.

## Estrutura

| Pasta | Conteúdo |
|---|---|
| `src/` | interface em React |
| `src-tauri/` | janela, permissões e comandos. `fresta-admin` é o único programa que roda como administrador |
| `crates/core` | regras e tipos: alvo, endereço, modelo e preferências |
| `crates/platform` | dados do Windows, credenciais e execução de programas |
| `crates/services` | instalador, Docker, WSL, Strix, Ollama, OpenRouter e a abertura do terminal |
| `docs/decisions` | decisões de arquitetura e seus motivos |

## Regras do projeto

- **Comando novo:** inclua em `src-tauri/build.rs` e em `src-tauri/capabilities/main.json`. Um teste confere.
- **Nada vira script:** valores da pessoa vão por argumentos separados ou variáveis de ambiente, nunca dentro de um texto de comando.
- **WSL:** use `wsl.exe --exec`. Com `--`, o texto passa por mais um shell.
- **Versões fixas:** ao trocar a versão de um componente, atualize também o tamanho e a soma em `crates/services/src/components.rs`.
- **Regras de segurança fora da interface:** a tela pode repetir uma conferência, mas quem decide é o Rust.
