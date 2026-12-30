# 0007: o MSI instala o aplicativo, o assistente instala o resto

## Por quê
- Um MSI não pode rodar outro MSI (o do WSL) nem continuar depois de um reinício. O assistente roda na primeira abertura e pode ser repetido.

## Como continua de onde parou
- Cada etapa olha o computador antes de agir. Nenhum arquivo diz "etapa 3 concluída", então nada fica dessincronizado.
- `setup.json` guarda só dois fatos que o Windows não informa: quando o WSL foi ativado (para saber se já houve reinício) e qual Ubuntu nós criamos.
- Depois do reinício, `RunOnce` abre o aplicativo uma vez.

## Confiança
- Versões e somas SHA-256 são fixas em `components.rs`. O Ubuntu vem da lista da Microsoft, a mesma do `wsl --install`, porque a Canonical muda os endereços.
- O arquivo fica travado entre a conferência e a execução, para ninguém trocá-lo no meio.
- Docker e Ollama também precisam da assinatura digital da empresa.

## Administrador
- Só a ativação do WSL precisa. Docker (`--user`, recomendado por eles) e Ollama instalam para o usuário atual.
- `strix-desktop-admin.exe` faz só isso, sem opções, e não confia em quem o abriu: copia o pacote para a própria pasta, em Arquivos de Programas, e confere essa cópia. Na pasta da pessoa, um atalho poderia ser trocado depois da conferência.
- A licença do Docker é aceita pela pessoa na tela. O serviço recusa instalar sem isso.

## Ubuntu
- Se já existe uma distribuição com WSL 2, ela é usada, e nada além da pasta `~/.strix` muda.
- O Ubuntu criado por nós tem um usuário `strix` sem senha, que não vira administrador do Ubuntu. Ele está no grupo `docker`, que o Strix exige e que dá controle total sobre o Docker.
- Só é possível apagar pelo aplicativo o Ubuntu que ele criou. O identificador do Windows é comparado, não só o nome.

## Interrupção
- Só downloads podem ser pausados. Fechar o aplicativo espera o instalador atual terminar. Cortar um instalador no meio poderia deixar um programa quebrado.
