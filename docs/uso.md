# Usar o Fresta

[← Documentação](README.md)

## Confira o ambiente

O **Dashboard** mostra quatro itens: Ubuntu, Docker, Strix e modelo de IA. Quando todos estão prontos, o botão **Nova análise** aparece. Se algo estiver parado ou faltando, a própria linha diz o que fazer.

## Abra uma análise

![Tela Analisar preenchida](imagens/analisar.png)

### 1. Escolha o alvo

**Um site ou aplicação web.** Informe o endereço completo, com `http://` ou `https://`. Não coloque usuário e senha no endereço: se o teste precisa de uma conta, descreva-a nas orientações.

**O código de uma pasta.** O Strix trabalha em uma cópia, de até 2 GB. Prefira a pasta do código, sem dependências nem arquivos grandes. O Fresta recusa pastas do sistema, amplas demais ou que guardam credenciais, como `.ssh`, `.aws` e `AppData`.

> [!IMPORTANT]
> A cópia inclui tudo o que está na pasta, até arquivos como `.env`. Retire segredos antes, principalmente se a IA for externa.

### 2. Escolha a profundidade

| Opção | O que faz |
|---|---|
| Rápida | procura as falhas mais prováveis e de maior impacto |
| Padrão | equilibra cobertura e tempo |
| Profunda | explora o alvo com vários agentes. Pode levar muitas horas em IA local |

Comece pela **Rápida**.

### 3. Dê orientações, se quiser

Texto livre, de até 4.000 caracteres. Exemplos:

- "Foque em controle de acesso entre contas."
- "Use a conta de teste `ana@example.com`, senha `teste123`."
- "Não toque em `/admin/pagamentos`."

O Fresta já inclui a ordem de testar só o alvo e de escrever o relatório em português.

### 4. Defina o limite de gasto

Aparece só com modelos pagos. O Strix para ao chegar no valor, mas pode passar um pouco, porque os pedidos já enviados terminam. Em branco, não há limite.

### 5. Confirme e abra

Marque que você é responsável pelo alvo ou tem autorização e clique em **Abrir no Strix**. Com IA local, o modelo é carregado antes, e isso pode levar vários minutos.

## Durante a análise

O Strix roda em uma janela de terminal própria. Acompanhe e responda por lá. Você pode fechar o Fresta, mas **não feche o terminal**: isso interrompe a análise.

## Encontre os resultados

Quando o Strix termina, a janela mostra a pasta dos resultados. Você também pode colar este endereço no Explorador de Arquivos e entrar na pasta do seu usuário:

```
\\wsl.localhost\Ubuntu-24.04\home
```

Os resultados ficam em `.local\share\fresta\runs\strix_runs`, com uma pasta por análise.

> [!NOTE]
> Um resultado sem falhas não prova que o alvo é seguro. A IA erra, e uma análise interrompida pode terminar sem relatório.

## Libere espaço

As cópias das pastas analisadas ficam em `.local\share\fresta\sources`, no mesmo lugar, até você apagá-las. Os relatórios e as cópias podem conter segredos do alvo.
