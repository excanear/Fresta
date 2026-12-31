Segunda versão beta do Fresta Intelligence, para testes. **Se você instalou a beta 1, atualize:** basta abrir o novo instalador.

**O que mudou**
- O Docker Desktop vem com o acesso pelo Ubuntu desligado, e a beta 1 não o ligava. A instalação parava no fim com "O Docker está ligado, mas Ubuntu-24.04 não o alcança". Agora o assistente liga esse acesso antes de iniciar o Docker.
- O assistente espera até 2 minutos pela conexão entre o Docker e o Ubuntu e a confere em cada nova tentativa. Antes, uma nova tentativa podia dizer "Tudo instalado" sem conferir.
- Se o Docker já estiver aberto, o Fresta não o reinicia. Nesse caso, ele mostra onde ativar o acesso.

O aplicativo instala o que o agente de pentest [Strix](https://github.com/usestrix/strix) precisa, configura a IA (OpenRouter ou Ollama) e abre o Strix em um terminal, com o alvo já preenchido.

**Antes de instalar**
- Requer Windows 10 22H2 ou Windows 11 23H2 ou mais novo, x64, com virtualização ativada e cerca de 40 GB livres.
- O instalador não é assinado. O Windows vai mostrar "fornecedor desconhecido". Confira o arquivo com `Get-FileHash` e compare com `SHA256SUMS.txt`.
- Faça um ponto de restauração. O assistente instala o WSL, o Ubuntu e o Docker Desktop, e reinicia o computador.

**Limitações conhecidas**
- A instalação de todos os componentes passou em um Windows Server 2025 descartável, com o suporte ao Linux do Windows já ativado e sem reiniciar. Ainda falta testar em um Windows 10 ou 11 limpo, com o reinício.
- Nenhuma análise foi concluída por esta versão até o relatório.
- A IA local exige uma máquina forte. Os modelos gratuitos do OpenRouter têm um limite diário que uma análise pode gastar em minutos.

Use só em alvos seus ou com autorização. O Strix executa ataques reais.
