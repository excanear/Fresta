# 3. Uma ponte privada liga o Ubuntu ao Ollama deste computador

Data: 2026-12-30. Medido no Windows 10 com WSL 3.0.5 em modo NAT.

**Problema:** o Strix roda no Ubuntu e o Ollama no Windows. O `127.0.0.1` de um não é o do outro. O caminho comum é o Ollama escutar em `0.0.0.0` e o Strix usar o IP do WSL, mas isso abre o Ollama para a rede e o IP muda.

**Decisão:** um pequeno servidor em Python escuta só no `127.0.0.1` do Ubuntu e entrega cada conexão a `strix-desktop-relay.exe`, que se conecta ao `127.0.0.1` do Windows.

**Por quê**
- Nenhuma porta abre na rede. Não exige firewall, administrador nem IP fixo.
- Protótipo: cerca de 70 ms por conexão, streaming sem retenção, 5 MB íntegros e 8 conexões simultâneas.
- O servidor termina quando sua entrada padrão fecha, então não sobrevive ao aplicativo.

**Exige** Python 3 na distribuição, `interop` ligado e os discos do Windows montados no WSL.

**Iniciar o Ollama:** o aplicativo abre o programa oficial com `OLLAMA_HOST=127.0.0.1`, sem alterar a variável do Windows. Se o Ollama já estiver ligado e aberto à rede, o aplicativo só avisa.

**Alternativa descartada:** o modo de rede espelhado do WSL, que exige Windows 11.
