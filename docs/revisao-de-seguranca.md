# Revisão de segurança do código

Texto técnico, para quem desenvolve. Para usar o aplicativo, veja [Segurança e privacidade](seguranca.md).

Revisão de 30/12/2026, sobre todo o código. Foi feita por quem escreveu o aplicativo. Ainda não houve uma revisão externa.

## O que o aplicativo garante
- **Interface sem poder próprio.** Ela só chama os comandos listados em `src-tauri/capabilities/main.json`. Não acessa arquivos, rede nem terminal.
- **Nada vira comando.** Textos chegam aos programas como argumentos separados, variáveis de ambiente ou entrada padrão, nunca dentro de um script.
- **Só redes privadas para o Ollama.** Ele precisa estar neste computador ou em um endereço privado. Nomes são conferidos depois de resolvidos.
- **Nenhuma porta aberta na rede.** A ponte entre o Ubuntu e o Ollama só escuta dentro do próprio computador.
- **Downloads conferidos** por soma SHA-256 fixa e, no Docker e no Ollama, pela assinatura da empresa. O arquivo fica travado até ser executado.
- **Um único programa administrador**, que só ativa o WSL e não confia em quem o abriu.
- **Autorização explícita** antes de cada análise, conferida também fora da interface.
- **Telemetria do Strix desligada.**
- **IA externa só com aceite.** A chave do OpenRouter fica no Gerenciador de Credenciais do Windows, e o limite de gasto salvo é sugerido em cada análise paga. A pessoa pode mudá-lo ou apagá-lo. Veja as decisões [8](decisions/0008-ia-externa.md) e [9](decisions/0009-instalador-e-launcher.md).

## O que ele não garante
- **Com IA externa, os dados saem do computador:** código, respostas do alvo, segredos encontrados e falhas. Nos modelos pagos, o aplicativo pede só provedores que não treinam com eles, mas não tem como conferir. Os gratuitos podem treinar, e por isso têm um aceite separado.
- **A chave do OpenRouter** pode ser lida por outros programas da mesma conta do Windows. Durante a análise, ela fica na memória do Strix, e uma cópia passa até um segundo em disco. Limite o gasto da chave também no site do OpenRouter.
- **O escopo é uma instrução à IA, não um bloqueio de rede.** O agente recebe a ordem de testar só o alvo, mas nada impede tecnicamente que acesse outros endereços, inclusive na rede local. Um site malicioso pode tentar enganá-lo. Prefira ambientes de teste.
- **Outra máquina com Ollama por `http://`** recebe os dados sem criptografia. Quem estiver na mesma rede pode lê-los. Use uma VPN privada ou `https://`.
- **A pasta avaliada é copiada inteira**, inclusive arquivos como `.env`, e a IA pode lê-los. O original não é alterado. A cópia fica no Ubuntu, em `~/.local/share/fresta/sources`, até a pessoa apagá-la. O aplicativo recusa pastas do sistema, amplas demais ou com credenciais.
- **Os relatórios podem conter segredos** encontrados no alvo. Eles ficam no Ubuntu, sem criptografia própria.
- **Quem controla a conta do Windows controla o aplicativo.** Outros programas da mesma pessoa podem ler os dados dele.
- **Instalar fora de Arquivos de Programas** enfraquece a proteção do programa administrador, porque outras pessoas podem conseguir gravar na pasta.

## Corrigido nesta revisão
1. O programa administrador conferia o pacote na pasta da pessoa, onde um atalho poderia ser trocado entre a conferência e a instalação. Também achava o Windows por uma variável de ambiente.
2. Um título de falha que começasse com `=` seria executado como fórmula ao abrir o CSV.
3. Fechar a janela no meio de um instalador não pedia confirmação.

## Bibliotecas
435 bibliotecas Rust foram consultadas na base OSV, sem vulnerabilidades conhecidas. Três estão sem manutenção (`zvariant`, `zvariant_derive` e `zbus_names`), mas só são usadas no Linux e não entram no aplicativo. `npm audit` não encontrou nada.
