# 4. O contexto da IA é pedido, conferido e nunca cortado em silêncio

Data: 2026-12-30. Medido com Strix 1.8.1 e Ollama 0.40.26.

**Problema:** o primeiro pedido do Strix tem cerca de 54 mil tokens. O Strix não diz ao Ollama de quanto contexto precisa. O Ollama usa o padrão dele, corta o começo do pedido e não devolve erro.

**Decisão**
- Antes de cada avaliação, o aplicativo abre o modelo com 131.072 tokens ou, se não couber, 98.304. Depois lê em `/api/ps` quanto o Ollama concedeu de fato. Menos de 98.304 impede o início.
- O Strix recebe `LLM_EXTRA_BODY={"options":{"num_ctx":N},"truncate":false}`. Com `num_ctx` fora de `options`, o valor vai para o lugar errado do pedido. Com `truncate: false`, o Ollama recusa o excesso em vez de cortar.
- `STRIX_CONTEXT_FALLBACK_TOKENS=N`, `STRIX_CONTEXT_BUFFER_TOKENS=N-2000`, `STRIX_CONTEXT_KEEP_TOKENS=2000` e `STRIX_TOOL_OUTPUT_MAX_TOKENS=4000`.

**Por que esses valores:** o Strix não reconhece a recusa do Ollama ("exceeds the available context size") como contexto cheio e repete o pedido. Ele só decide resumir a conversa no início de um ciclo ou de uma repetição, e subestima o tamanho dela. Com essa reserva, toda repetição resume. Testado: recusa, resumo, continuação e conclusão.

**Limite conhecido:** o Strix repete no máximo cinco vezes por agente. Uma avaliação longa pode terminar por isso. O progresso fica salvo e dá para retomar.
