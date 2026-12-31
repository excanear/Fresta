# Desinstalar

[← Documentação](README.md)

Siga nesta ordem. Os dois primeiros passos são feitos dentro do Fresta.

> [!CAUTION]
> Apagar o Ubuntu remove todos os resultados e qualquer outro arquivo guardado nele. Copie antes o que quiser manter.

1. **Remova a chave.** Em **Modelos de IA**, com o OpenRouter escolhido, clique em **Remover chave**. Se não for mais usá-la, apague-a também no site do OpenRouter.
2. **Apague o Ubuntu.** Em **Configurações**, clique em **Apagar o Ubuntu-24.04**. O botão só aparece se foi o Fresta que o criou.
3. **Remova o Fresta** em Configurações do Windows, Aplicativos.
4. **Remova o Docker Desktop e o Ollama**, se nenhum outro programa os usa. Eles estão na mesma lista. Remover o Docker Desktop pode apagar imagens e contêineres de outros projetos.
5. **Apague as sobras**, se quiser: `%APPDATA%\br.frestaintelligence.windows` e `%LOCALAPPDATA%\br.frestaintelligence.windows`.

O WSL continua instalado, porque é um recurso do Windows que outros programas podem usar.
