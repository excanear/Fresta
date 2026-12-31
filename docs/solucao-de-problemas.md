# Solução de problemas

[← Documentação](README.md)

Comece por **Sistema**, **Verificar de novo**. Muitas falhas se resolvem com um reinício do Windows, e o que já foi instalado é aproveitado.

## Instalação

**"A virtualização está desligada neste computador."**
Ligue-a na BIOS ou UEFI, com o nome Intel VT-x, Intel Virtualization Technology, AMD-V ou SVM. O manual do computador mostra como entrar lá.

**"O Windows não recebeu a autorização de administrador."**
Clique em **Continuar** e escolha **Sim** na pergunta do Windows.

**"O Windows não conseguiu ativar o WSL."**
Instale as atualizações pendentes do Windows, reinicie e tente de novo.

**"O arquivo baixado não é o original e foi apagado."**
Tente de novo. Se repetir, algo na rede pode estar alterando os downloads, como um proxy ou antivírus.

**O download parou.**
Confira a internet e clique em **Continuar**. Ele segue de onde parou.

## Docker

**"O Docker está ligado, mas Ubuntu-24.04 não o alcança."**
No Docker Desktop, abra **Settings**, **Resources**, **WSL integration**, ative `Ubuntu-24.04` e aplique. O Fresta liga isso sozinho quando inicia o Docker. Se o Docker já estava aberto, ele não mexe, para não parar seus contêineres.

**"O Docker Desktop não iniciou."**
Abra o Docker Desktop pelo Menu Iniciar e veja se ele pede alguma ação.

**Sobrou um contêiner `strix-sandbox` ligado.**
Isso pode acontecer quando o terminal é fechado à força. Se não houver análise em andamento, apague-o em **Containers**, no Docker Desktop.

## IA

**"O OpenRouter recusou a chave."**
Ela pode ter sido apagada ou desativada. Crie outra no site, em **Keys**.

**"Os pedidos gratuitos de hoje acabaram."**
Espere até as 21h, no horário de Brasília, ou use um modelo pago.

**"O Ubuntu não alcança o OpenRouter."**
Uma VPN ou um firewall pode estar bloqueando a rede do WSL. Desligue a VPN e verifique de novo.

**Falta memória com o Ollama.**
Feche outros programas, escolha um modelo menor, use outra máquina ou mude para o OpenRouter.

**"Este modelo não consegue executar o Strix."**
Veja [os requisitos do modelo](ia.md#ollama).

## Análise

**O botão "Abrir no Strix" está apagado.**
Falta o alvo, a autorização ou algum componente. O **Dashboard** mostra o que não está pronto.

**"Esta pasta é do sistema ou ampla demais."**
Escolha a pasta do projeto, e não a pasta do usuário ou a raiz do disco.

**"A pasta tem mais de 2 GB."**
Escolha só o código, sem dependências, vídeos ou bancos de dados.

**A análise terminou sem relatório.**
Ela provavelmente parou antes do fim, por limite de pedidos, limite de gasto ou falha da IA. O que foi registrado fica na [pasta dos resultados](uso.md#encontre-os-resultados). O Strix consegue retomar uma análise, mas o Fresta 1.0.0 ainda não oferece essa opção.

**A janela fechou ou mostrou outro erro.**
Copie a mensagem e abra uma issue.

## Pedir ajuda

[Abra uma issue](https://github.com/excanear/Fresta/issues/new/choose) com a versão do Fresta, a versão do Windows, o que você fez e a mensagem exata. **Retire chaves, endereços de alvos e resultados**, porque a issue é pública.
