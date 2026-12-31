# 0006: resultados vêm do Strix, modelos vêm do Ollama

**Substituída pela decisão 9** na parte de resultados: o relatório passa a ser mostrado pela CLI do Strix, não pelo aplicativo. A parte de modelos segue valendo para a configuração da IA.

## Resultados
- As telas leem os arquivos do Strix na hora. Não existe cópia nem banco próprio, então nada fica desatualizado.
- Os textos são escritos por uma IA e podem conter material do alvo. A interface os transforma em elementos simples, nunca em HTML, e não cria links.
- CSV, JSON e SARIF exportados são os arquivos do próprio Strix. O CSV ganha a marca UTF-8, sem a qual o Excel erra os acentos. O Markdown é nosso, em português.
- O arquivo só é gravado onde a pessoa escolheu na janela do Windows. A interface não envia caminhos.
- A janela de salvar começa em Downloads. O acesso controlado a pastas do Windows bloqueia programas desconhecidos em Documentos e na Área de Trabalho, com um "Arquivo não encontrado" enganoso (visto nesta máquina). O aplicativo respeita a proteção; a tela explica.
- O Strix recebe a ordem de escrever em português. Não há garantia de que o modelo obedeça.

## Modelos
- O download usa `/api/pull` e só conta como concluído quando o Ollama responde `success`. Erros chegam com HTTP 200, dentro do texto.
- Fechar a conexão cancela. O Ollama guarda o que baixou e continua depois.
- São aceitos só nomes do catálogo público. Um nome com servidor (`host/a/b`) mandaria o Ollama buscar em outro endereço.
- O teste abre o modelo como uma avaliação abriria, faz um pedido real e mede leitura, escrita e uso da placa de vídeo.
- As sugestões têm tamanho, contexto e ferramentas lidos do registro do Ollama em 30/12/2026. **Nenhuma foi testada com o Strix.** `src/lib/models.ts` guarda a lista.
- O qwen2.5:3b, citado no pedido inicial, não aparece porque aceita só 32 mil tokens (ver 0004).
