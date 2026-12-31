# 8. IA externa pelo OpenRouter, com a chave da pessoa

**Reduzida pela decisão 9:** vale a escolha de provedor, a chave no cofre e a filtragem de modelos. O limite de gasto e o aceite por avaliação, que dependiam do supervisor, saem; o gasto passa a ser do Strix.

Data: 2026-12-30. Muda a decisão 2, que proibia provedores externos.

**Por quê:** a IA local exige uma máquina forte, com 96 mil tokens de contexto na memória. Quase ninguém tem, e nem o computador onde o aplicativo foi feito aguenta.

**Caminhos considerados**
- **Só OpenRouter (escolhido):** uma chave para muitos modelos, com preço, contexto e suporte a ferramentas informados para cada um.
- Lista de provedores: mais telas e testes. OpenAI, Anthropic e Google recusam a maior parte dos testes de segurança sem um cadastro especial, segundo a documentação do Strix.
- Campo livre: fácil de errar.

**Decisão**
- O Ollama continua sendo o padrão. Com IA externa, o assistente não instala o Ollama.
- **Aceite:** sem ele, o aplicativo não troca para a IA externa nem inicia uma avaliação com ela. A regra é conferida fora da interface.
- **Chave:** fica no Gerenciador de Credenciais do Windows e só é salva depois que o OpenRouter a aceita. Não volta para a interface, não vai para `settings.json` e chega ao supervisor pela entrada padrão, nunca pela linha de comando.
- **Cópia do Strix:** ele grava as variáveis em `~/.strix/cli-config.json`. O supervisor apaga o arquivo a cada segundo durante a avaliação e de novo no fim.
- **Treino:** pedidos a modelos pagos levam `provider.data_collection = "deny"`.
- **Modelos:** só os que usam ferramentas, têm 98.304 tokens de contexto ou mais e têm preço conhecido. Ficam de fora os `:batch`, que demoram horas.
- **Modelos gratuitos (`:free`), desde 2026-12-31:** ficaram de fora no começo, mas são o único jeito de usar o aplicativo sem máquina forte nem dinheiro. Exigem um segundo aceite, também conferido fora da interface, porque os pedidos levam `data_collection = "allow"`. Nunca são escolhidos sozinhos. O aplicativo mostra os pedidos que restam no dia e não inicia sem nenhum. Se acabarem no meio, a avaliação para e pode ser retomada.
- **Limite de gasto:** sempre existe nos modelos pagos, com `--max-budget`. O padrão é 5 dólares por avaliação. O Strix soma o gasto desde o começo, então retomar usa o que já foi gasto mais um novo limite.

**Testado** com o Strix 1.8.1 e um OpenRouter simulado: parada no limite, retomada sem repetir passos e nenhum arquivo com a chave depois do fim.

Em 2026-12-31, também com um modelo gratuito simulado que esgota os pedidos: parada com o motivo certo, retomada sem repetir passos e custo zero.

**Limites conhecidos**
- Quando os pedidos gratuitos acabam, o Strix ainda tenta de novo por uns 8 minutos antes de parar.
- O gasto pode passar do limite pelo custo dos pedidos que já estavam em andamento.
- Se o Ubuntu for desligado à força no primeiro segundo, a cópia da chave pode ficar no disco, legível só pelo usuário, até a próxima avaliação.
- A promessa de não treinar é do provedor. O aplicativo não tem como conferir.
