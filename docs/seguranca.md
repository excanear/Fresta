# Segurança e privacidade

[← Documentação](README.md)

O Strix é uma ferramenta de ataque. Esta página diz o que o Fresta protege e o que fica por sua conta.

## Antes de tudo: autorização

Teste só sistemas seus ou com autorização de quem responde por eles. Testar sem autorização pode ser crime. Prefira um ambiente de teste, com dados falsos e cópia de segurança, porque o Strix pode alterar ou apagar dados do alvo.

## O que o Fresta protege

- **Downloads.** O WSL, o Docker Desktop, o Ollama e o Strix são conferidos por uma soma SHA-256 fixa. O Ubuntu é conferido pela soma que a Microsoft publica. O Docker e o Ollama também têm a assinatura da empresa verificada.
- **Permissão de administrador.** Só um programa pequeno a usa, e ele só ativa o WSL.
- **Sua pasta.** O Strix recebe uma cópia, e a original não é alterada.
- **Sua chave.** Ela fica no Gerenciador de Credenciais do Windows e não aparece em linhas de comando.
- **Sua rede.** A ligação entre o Strix e o Ollama deste computador não abre portas para outras máquinas.
- **Telemetria.** A do Strix fica desligada.
- **Consentimento.** Cada análise exige confirmar a autorização, e a IA externa exige um aceite separado.

## O que o Fresta não protege

- **O escopo é uma instrução, não um bloqueio.** A IA recebe a ordem de testar só o alvo, mas nada a impede tecnicamente de acessar outros endereços, inclusive na sua rede. Um site malicioso pode tentar enganá-la.
- **A IA externa vê o que o Strix lê:** código, respostas do site, segredos, dados pessoais e falhas. Tudo passa pelo OpenRouter e pela empresa que roda o modelo, que pode ficar em outro país.
- **Modelos gratuitos podem treinar com os seus dados.**
- **A chave passa pelo disco por instantes.** O Strix grava uma cópia dela no Ubuntu durante a análise. O Fresta apaga esse arquivo a cada segundo e no fim. Limite também o gasto da chave no site do OpenRouter.
- **Cópias e relatórios ficam no Ubuntu sem criptografia própria**, até você apagá-los.
- **Quem controla a sua conta do Windows** pode ler os dados do aplicativo e a chave.

## Para onde os dados vão

| Dado | Destino |
|---|---|
| Código e respostas do alvo, com OpenRouter | OpenRouter e a empresa que roda o modelo |
| Código e respostas do alvo, com Ollama | só a máquina onde o Ollama roda |
| Chave do OpenRouter | Gerenciador de Credenciais do Windows e, durante a análise, o Strix no Ubuntu |
| Resultados e cópias | o Ubuntu, neste computador |

## Revisão

A revisão de segurança do Fresta foi feita por quem o desenvolve. Ainda não houve uma revisão externa. O código é aberto, e os [detalhes técnicos da revisão](revisao-de-seguranca.md) também. O instalador não tem assinatura digital, então [confira o arquivo](instalacao.md#2-confira-o-arquivo) antes de abrir.

Encontrou uma falha? Use o [canal privado](../SECURITY.md).
