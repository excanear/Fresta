Primeira versão estável do Fresta Intelligence. **Se você tem uma beta, atualize:** basta abrir o novo instalador.

O aplicativo instala o que o agente de pentest [Strix](https://github.com/usestrix/strix) precisa, configura a IA (OpenRouter ou Ollama) e abre o Strix em um terminal, com o alvo já preenchido. Dali em diante, a análise é com o Strix.

O programa é igual ao da beta 2, que corrigiu a ligação entre o Docker e o Ubuntu em computadores novos.

**Antes de instalar**
- Requer Windows 10 22H2 ou Windows 11 23H2 ou mais novo, x64, com virtualização ativada e cerca de 40 GB livres.
- O instalador não é assinado. O Windows vai mostrar "fornecedor desconhecido". Confira o arquivo com `Get-FileHash` e compare com `SHA256SUMS.txt`.
- Faça um ponto de restauração. O assistente instala o WSL, o Ubuntu e o Docker Desktop, e reinicia o computador.

**Limitações conhecidas**
- A instalação de todos os componentes passou em um Windows Server 2025 descartável, com o suporte ao Linux do Windows já ativado e sem reiniciar. Ainda não foi testada em um Windows 10 ou 11 recém-instalado.
- O Strix abre e se conecta à IA, mas ainda não acompanhamos uma análise até o relatório final.
- A IA local exige uma máquina forte. Os modelos gratuitos do OpenRouter têm um limite diário que uma análise pode gastar em minutos, antes do relatório.
- Se o Docker Desktop já estiver aberto e sem acesso pelo Ubuntu, é preciso ativar o acesso nas configurações dele. O Fresta mostra onde.

Use só em alvos seus ou com autorização. O Strix executa ataques reais.
