# Escolher a IA

[← Documentação](README.md)

O Strix usa uma IA para planejar e executar os testes. A qualidade da análise depende muito do modelo.

| Sua situação | Sugestão |
|---|---|
| Computador comum, alvo que pode ir para um serviço externo | OpenRouter pago, com limite de gasto baixo |
| Quer só experimentar, com código público ou de teste | OpenRouter gratuito |
| Os dados não podem sair da sua rede, e você tem uma máquina forte | Ollama |

![Tela Modelos de IA com o OpenRouter](imagens/modelos.png)

## OpenRouter

1. Crie uma conta em [openrouter.ai](https://openrouter.ai) e uma chave em **Keys**.
2. No site, defina quanto essa chave pode gastar. É uma proteção além do limite do Fresta.
3. No Fresta, em **Modelos de IA**, escolha **IA externa, pelo OpenRouter**, leia o aviso e confirme.
4. Cole a chave e clique em **Verificar e salvar**.
5. Escolha o modelo. A lista mostra só os que conseguem executar o Strix, com o preço por milhão de tokens lidos e escritos.

### Modelos pagos

A cobrança é feita pelo OpenRouter, na sua conta. O Fresta sugere um limite de US$ 5 por análise, que você pode mudar. Ele pede só empresas que não usam os dados para treino, mas não tem como conferir.

### Modelos gratuitos

Os dados enviados podem ser guardados e usados para treino. Use só com código público ou de teste.

O OpenRouter permite 50 pedidos gratuitos por dia, ou 1.000 para contas que já compraram pelo menos 10 créditos, conforme a [página de perguntas dele](https://openrouter.ai/docs/faq). A contagem reinicia às 21h, no horário de Brasília.

**Cinquenta pedidos costumam ser pouco.** Em um teste nosso, com uma loja de exemplo pequena, eles acabaram em cerca de 4 minutos. O Strix já tinha comprovado 5 das 6 falhas plantadas, mas ainda não havia escrito o relatório.

## Ollama

A IA roda neste computador ou em outra máquina da sua rede, e os dados não vão para um serviço externo.

1. Baixe um modelo pelo próprio Ollama. O Fresta ainda não baixa modelos.
2. Em **Modelos de IA**, escolha **Nas minhas máquinas, com o Ollama**.
3. Informe se ele está neste computador ou em outra máquina e clique em **Salvar e verificar**.
4. Clique em **Testar** no modelo e depois em **Usar este modelo**.

O modelo precisa:

- saber usar ferramentas;
- aceitar pelo menos 96 mil tokens de contexto;
- rodar na sua máquina, e não na nuvem do Ollama.

O Fresta bloqueia os que não atendem. Modelos com menos de 30 bilhões de parâmetros funcionam, mas erram com frequência.

**Memória.** Depois de carregar o modelo neste computador, precisam sobrar 4 GB livres para o Ubuntu e o Docker. Sem isso, o Fresta descarrega o modelo e avisa.

**Outra máquina.** Com `http://`, os dados passam pela rede sem criptografia. Use uma rede de confiança, uma VPN privada ou `https://`. O Fresta aceita só endereços da rede privada.
