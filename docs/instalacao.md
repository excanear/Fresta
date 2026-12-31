# Instalação

[← Documentação](README.md)

Reserve de 30 minutos a algumas horas, conforme a sua internet. O computador reinicia uma vez.

## Antes de começar

- **Crie um ponto de restauração.** O assistente instala o WSL, o Ubuntu e o Docker Desktop.
- **Confira a virtualização.** No Gerenciador de Tarefas, em Desempenho, CPU, "Virtualização" deve estar "Habilitado". Se não estiver, ligue-a na BIOS ou UEFI. O nome costuma ser Intel VT-x, Intel Virtualization Technology, AMD-V ou SVM.
- **Veja a licença do Docker Desktop.** Ele é gratuito para uso pessoal, ensino e empresas pequenas. Empresas com mais de 250 funcionários ou mais de US$ 10 milhões de receita anual precisam pagar.

## 1. Baixe

Na [versão mais recente](https://github.com/excanear/Fresta/releases/latest), baixe para a mesma pasta:

- `Fresta-Intelligence-x64.msi`
- `SHA256SUMS.txt`

## 2. Confira o arquivo

Abra o PowerShell na pasta dos downloads e rode:

```powershell
(Get-FileHash .\Fresta-Intelligence-x64.msi).Hash -eq (Get-Content .\SHA256SUMS.txt).Split(" ")[0]
```

O resultado deve ser `True`. Se for `False`, apague o arquivo e baixe de novo.

## 3. Instale o Fresta

Abra o MSI. Ele ainda não tem assinatura digital, então o Windows mostra "fornecedor desconhecido". Se aparecer "O Windows protegeu o computador", clique em **Mais informações** e em **Executar assim mesmo**, mas só depois de conferir o arquivo no passo 2.

Mantenha a pasta sugerida, em Arquivos de Programas. Outra pasta pode enfraquecer a proteção do programa que roda como administrador.

## 4. Prepare o computador

O Fresta abre em **Preparar este computador** quando falta algo.

![Lista do que será instalado, com o tamanho de cada download](imagens/preparar.png)

1. Aceite a licença do Docker Desktop e clique em **Instalar**.
2. O Windows pede autorização de administrador para ativar o WSL. Escolha **Sim**.
3. Clique em **Reiniciar agora** quando o aplicativo pedir. Salve seus trabalhos antes.
4. Depois de entrar no Windows, o Fresta abre sozinho. Clique em **Instalar** para continuar.

O título muda para **Tudo instalado** no fim. Durante um download, você pode clicar em **Pausar** e continuar depois.

| Componente | Download |
|---|---|
| WSL | 0,3 GB |
| Ubuntu 24.04 | 0,4 GB |
| Docker Desktop | 0,6 GB |
| Strix | 0,1 GB |
| Ferramentas de teste | 1,5 GB |
| Ollama, só para IA nas suas máquinas | 2 GB |

O Ollama aparece na lista enquanto a opção do Ollama neste computador estiver ativa. Se você vai usar o OpenRouter, escolha-o antes em **Modelos de IA**, e o Ollama sai da lista.

## 5. Escolha a IA

Sem uma IA configurada, o Strix não abre. Siga [Escolher a IA](ia.md).

## Atualizar

Baixe o instalador novo, confira e abra. Ele substitui a versão anterior e mantém suas preferências e a chave.

O Docker Desktop, o Ollama e o WSL têm atualização própria. O Strix fica na versão testada com o Fresta.

---

Algo deu errado? Veja [Solução de problemas](solucao-de-problemas.md).
