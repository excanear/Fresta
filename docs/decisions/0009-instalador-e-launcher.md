# 9. O Fresta instala, configura e abre o Strix na CLI

Data: 2026-12-31. Muda o rumo do produto. Substitui a decisão 5 (supervisor de avaliações) e a decisão 6 (resultados vindos do Strix), e reduz a 8 à parte de configuração da IA.

**Por quê**
- A IA local exige uma máquina forte, que quase ninguém tem. A IA externa gratuita esbarra no limite de pedidos por dia: um teste real da lojinha de exemplo gastou os 50 pedidos em 4 minutos e parou antes de escrever o relatório, apesar de ter achado 5 das 6 falhas.
- Envolver o Strix numa interface própria era frágil. O aplicativo lia arquivos internos dele (`run.json`, `agents.db`), montava o relatório e controlava gasto. Tudo isso quebra a cada versão do Strix e vive correndo atrás dele.
- A CLI do Strix é madura e mantida pelos próprios autores, com TUI, aprovações, retomada e orçamento. Imitar isso é trabalho perdido.

**Caminhos considerados**
- **Interface própria rodando a avaliação por dentro (o que havia):** telas em português e guardas durante a avaliação, mas frágil, sempre atrasada em relação ao Strix, e com relatório vazio quando o gratuito acaba no meio.
- **Instalador mais configurador mais launcher (escolhido):** o Fresta resolve a parte chata (instalar e configurar) e entrega a execução à CLI do Strix.
- **Terminal embutido na janela do Fresta:** mais bonito, mas muito mais código e frágil; a TUI precisaria de uma ponte. Descartado.

**Decisão**

O Fresta faz três coisas e para por aí:

1. **Instala** os requisitos do Strix: WSL, Ubuntu, Docker Desktop, o binário do Strix e a imagem do sandbox. O Ollama é instalado só quando a pessoa escolhe IA local. Reaproveita o que já existe de checagem de requisitos e instalação.
2. **Configura** numa tela curta, em português: onde a IA roda (Ollama ou OpenRouter), a chave, o modelo, o alvo (pasta ou site) e o modo (rápida, padrão ou profunda).
3. **Abre** uma **janela de terminal separada do Windows** já rodando o Strix com tudo preenchido. Dali em diante, quem conduz é a TUI do Strix.

**Como a abertura funciona**
- O Fresta monta o comando `strix` com `--target` e `--scan-mode`, e passa a configuração da IA pelo ambiente (`STRIX_LLM`, `LLM_API_KEY` e afins), nunca na linha de comando.
- A CLI do Strix não configura nada sozinha: sem modelo e chave, ela mostra um erro e fecha. Por isso o passo de configuração é obrigatório antes de abrir.
- A chave do OpenRouter continua no Gerenciador de Credenciais do Windows, nunca em `settings.json`. O Fresta a lê na hora de abrir e a entrega ao processo.
- Alvos do tipo pasta: o caminho do Windows é convertido para o caminho do WSL, e o Strix monta a cópia no sandbox.
- **IA local:** o Fresta abre o modelo antes, confere o contexto e a memória (decisão 4) e só então abre a janela. A ponte até o Ollama deste computador (decisão 3) roda dentro da janela, então a análise continua se o Fresta fechar.
- O Strix usa uma pasta pessoal própria, `~/.local/share/fresta/home`, porque grava a chave e o endereço que recebe. A janela apaga esse arquivo a cada segundo e no fim. Os resultados ficam em `~/.local/share/fresta/runs`.
- **Pastas:** a janela copia a pasta para o Ubuntu, até 2 GB, e o Strix trabalha na cópia.
- **Regras mantidas fora da interface:** a autorização, os endereços e as pastas aceitos (`crates/core/src/request.rs`), e a ordem ao Strix para testar só o alvo.
- A janela é o Terminal do Windows quando existe, com recuo para o console padrão.

**O que sai**
- O supervisor no Ubuntu (`evaluations.py` e `evaluations.rs`), as telas de avaliação, relatório e falhas, e o controle de gasto, memória e pedidos feitos pelo aplicativo. Isso tudo passa a ser responsabilidade da CLI do Strix e da configuração da pessoa.

**O que fica**
- Instalador, checagem de requisitos, as telas de configuração da IA, o cofre da chave e as preferências.

**Limites conhecidos**
- A promessa de "nunca ver um terminal" acaba. Instalar fica fácil, mas usar é pela CLI do Strix. O público leigo ainda encontra um terminal no uso.
- Durante a execução não há mais os avisos em português nem as guardas do aplicativo. Valem os do Strix.
- O limite do gratuito, a retomada entre dias e o relatório continuam com o Strix. O Fresta não administra mais nada disso.
- Falta definir o que fazer com as avaliações que já existem na pasta do Ubuntu.
