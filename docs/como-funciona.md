# Como funciona

[← Documentação](README.md)

O Fresta prepara o ambiente e entrega a análise ao Strix, que roda sem alterações.

```mermaid
flowchart LR
  F["Fresta<br>instala, configura e abre"] --> T
  subgraph W["Seu Windows"]
    subgraph U["Ubuntu, no WSL"]
      T["Strix<br>conduz a análise"]
    end
    subgraph D["Docker Desktop"]
      S["Ambiente isolado<br>com as ferramentas"]
    end
    O["Ollama<br>opcional"]
  end
  T --> S
  S --> A["Alvo"]
  T -. "ou" .-> O
  T -. "ou" .-> R["OpenRouter"]
```

## Quando você clica em "Abrir no Strix"

1. O Fresta confere a autorização, o alvo, o Docker, o Strix e o modelo.
2. Com IA local, carrega o modelo e confere o contexto e a memória livre.
3. Abre uma nova janela no terminal padrão do seu Windows.
4. Se o alvo for uma pasta, copia-a para o Ubuntu.
5. Inicia o Strix com as suas escolhas. Daí em diante, quem conduz é o Strix.

## Versões instaladas

| Componente | Versão no Fresta 1.0.0 | Origem |
|---|---|---|
| WSL | 3.0.5 | Microsoft, no GitHub |
| Ubuntu | 24.04 | lista oficial da Microsoft |
| Docker Desktop | 4.99.0 | docker.com |
| Ollama, opcional | 0.40.26 | Ollama, no GitHub |
| Strix | 1.8.1 | Strix, no GitHub |
| Imagem de ferramentas | `strix-sandbox:1.4.2` | registro oficial do Strix |

Se você já tem um componente, o Fresta usa o seu. O Docker Desktop, o Ollama e o WSL podem se atualizar depois.

## Onde ficam os arquivos

**No Windows**

| Conteúdo | Local |
|---|---|
| Aplicativo | `C:\Program Files\Fresta Intelligence` |
| Preferências | `%APPDATA%\br.frestaintelligence.windows` |
| Downloads temporários e cache | `%LOCALAPPDATA%\br.frestaintelligence.windows` |
| Chave do OpenRouter | Gerenciador de Credenciais |

**No Ubuntu**, dentro da pasta do usuário

| Conteúdo | Local |
|---|---|
| Resultados | `.local/share/fresta/runs/strix_runs` |
| Cópias das pastas analisadas | `.local/share/fresta/sources` |
| Configuração do Strix usada pelo Fresta | `.local/share/fresta/home` |
| Programa do Strix | `.strix/bin` |

Quando o Fresta cria o Ubuntu, ele cria um usuário `strix` sem senha de administrador.
