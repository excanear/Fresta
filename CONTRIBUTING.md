# Como contribuir

Toda ajuda conta: relatar uma instalação, melhorar um guia ou corrigir o código.

## Antes de programar

- **Problema ou ideia:** abra uma [issue](https://github.com/excanear/Fresta/issues/new/choose). Para mudanças grandes, combine por lá antes.
- **Falha de segurança:** use o [canal privado](SECURITY.md).

## O que cabe no Fresta

O Fresta instala os requisitos, configura a IA e abre o Strix. Analisar o alvo e escrever o relatório é trabalho do [Strix](https://github.com/usestrix/strix). Mudanças na análise devem ir para lá.

## Enviar uma mudança

1. Prepare o ambiente com o [guia de desenvolvimento](docs/desenvolvimento.md).
2. Faça uma mudança por pull request e explique o motivo.
3. Inclua um teste quando mudar uma regra.
4. Rode antes de enviar:

```powershell
npm test
npm run build
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Textos da interface e dos guias são em português. Código, comentários e mensagens de commit são em inglês.

Não inclua chaves, endereços de alvos nem resultados de análises em issues, testes ou capturas de tela.

Ao enviar uma contribuição, você concorda em licenciá-la sob a [Apache 2.0](LICENSE.txt).
