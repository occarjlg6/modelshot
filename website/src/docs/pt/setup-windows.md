---
title: Modelshot no Windows
description: Instale o Modelshot no Windows pelo PowerShell ou com o pacote, sem privilégios de administrador.
---

O pacote é para Windows de 64 bits com Direct3D 12. Ele já inclui tudo o que é necessário, por isso você não precisa instalar o Visual C++, o WSL nem o Rust.

## Instalar com um comando

Abra o **PowerShell** pelo menu Iniciar e cole isto:

```powershell
irm {site}/install.ps1 | iex
```

Depois, abra o **Modelshot** pelo menu Iniciar. O comando `modelshot` funciona imediatamente no mesmo terminal e nos novos.

Tudo o que o instalador grava fica na sua conta de usuário:

| Local | O que é |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Os programas, os guias e as licenças |
| O menu Iniciar | Um atalho |
| O `PATH` do seu usuário | A pasta dos programas |
| **Configurações → Aplicativos** | Um item, para ver a versão e para remover o programa |

Para instalar uma versão específica em vez da mais recente:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> Os programas ainda não têm uma assinatura verificada de quem os publica. O Windows verifica os arquivos que um navegador baixa, e o PowerShell não marca para essa verificação os arquivos que ele baixa. Por isso, o aplicativo abre sem perguntas quando você o instala com o comando acima, e o Windows pode mostrar um aviso quando você baixa o pacote com um navegador. Use apenas o endereço que está nesta página.

## Instalar manualmente

1. Baixe na [página de versões]({repo}/releases) o arquivo que termina em `x86_64-pc-windows-msvc.zip` e o arquivo `.sha256` que está ao lado dele.
2. Compare os dois valores no PowerShell, na pasta do download. Eles precisam ser iguais. A diferença entre letras maiúsculas e minúsculas não importa:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Clique com o botão direito no ZIP, escolha **Extrair Tudo** e abra `modelshot-desktop.exe` na nova pasta. `modelshot.exe` é o comando, para uso em um terminal.

Não inicie os programas de dentro do ZIP sem extraí-lo.

## Windows em Arm

Não há pacote para processadores Arm. Neles, o Windows 11 consegue executar programas para processadores Intel, e o instalador usa o pacote para Intel. Ninguém testou o Modelshot nesses processadores ainda.

## Próximos passos

- [Seus primeiros cinco minutos](#your-first-five-minutes)
- [Atualizar](page:setup-update) ou [remover](page:setup-uninstall) o Modelshot
- [Problemas de instalação](page:setup-problems)
