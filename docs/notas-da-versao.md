Primeira versão beta do Fresta Intelligence, para testes.

O aplicativo instala o que o agente de pentest [Strix](https://github.com/usestrix/strix) precisa, configura a IA (OpenRouter ou Ollama) e abre o Strix em um terminal, com o alvo já preenchido.

**Antes de instalar**
- Requer Windows 10 22H2 ou Windows 11 23H2 ou mais novo, x64, com virtualização ativada e cerca de 40 GB livres.
- O instalador não é assinado. O Windows vai mostrar "fornecedor desconhecido". Confira o arquivo com `Get-FileHash` e compare com `SHA256SUMS.txt`.
- Faça um ponto de restauração. O assistente instala o WSL, o Ubuntu e o Docker Desktop, e reinicia o computador.

**Limitações conhecidas**
- A instalação dos componentes ainda não foi testada do começo ao fim em um Windows limpo.
- Nenhuma análise foi concluída por esta versão até o relatório.
- A IA local exige uma máquina forte. Os modelos gratuitos do OpenRouter têm um limite diário que uma análise pode gastar em minutos.

Use só em alvos seus ou com autorização. O Strix executa ataques reais.
