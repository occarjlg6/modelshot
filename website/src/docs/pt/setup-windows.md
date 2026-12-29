---
title: Instalar no Windows
description: Instale o Modelshot no Windows pelo PowerShell ou a partir do pacote, sem privilégios de administrador.
---

O pacote é compatível com o Windows de 64 bits. O aplicativo para desktop requer Direct3D 12. Visual C++, WSL e Rust não são necessários.

## Script de instalação

Execute no **PowerShell**:

```powershell
irm {site}/install.ps1 | iex
```

Depois, abra o **Modelshot** no menu Iniciar. O comando `modelshot` fica disponível no terminal atual e em novos terminais.

O script faz estas alterações, todas para o usuário atual:

| Local | Conteúdo |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Programas, documentação e licenças |
| Menu Iniciar | Um atalho |
| `PATH` do usuário | A pasta dos programas |
| **Configurações → Aplicativos** | Uma entrada que mostra a versão e desinstala o Modelshot |

Para instalar uma versão específica:

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

> Os programas ainda não têm uma assinatura verificada. O Windows verifica arquivos baixados por um navegador, mas não os baixados pelo PowerShell. Por isso, o aplicativo instalado com o script abre sem avisos, enquanto o Windows pode mostrar um para um pacote baixado no navegador. Execute o script somente a partir do endereço desta página.

## Instalação manual

1. Na [página de versões]({repo}/releases), baixe o arquivo que termina em `x86_64-pc-windows-msvc.zip` e o arquivo `.sha256` correspondente.
2. Compare os dois valores no PowerShell, na pasta do download. Eles devem ser iguais, sem diferenciar maiúsculas de minúsculas:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Clique com o botão direito no arquivo ZIP, selecione **Extrair Tudo** e abra `modelshot-desktop.exe` na nova pasta. `modelshot.exe` é o programa de linha de comando.
4. Na primeira vez, o Windows pode avisar que protegeu o computador, porque não conhece o fornecedor. Se os dois valores eram iguais, selecione **Mais informações** e depois **Executar assim mesmo**.

Extraia o arquivo ZIP antes de executar os programas.

> O [Controle Inteligente de Aplicativos](https://support.microsoft.com/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) do Windows 11 bloqueia todos os aplicativos sem assinatura verificada e não permite exceção para um único aplicativo. Se ele estiver ativado, o Modelshot não inicia, qualquer que seja a forma de instalação.

## Windows em Arm

Não há pacote para Arm. O script instala o pacote para Intel, que o Windows 11 executa por emulação. Essa configuração não foi testada.

## Próximas etapas

- [Início rápido](#quickstart)
- [Atualizar](page:setup-update) ou [desinstalar](page:setup-uninstall)
- [Problemas de instalação](page:setup-problems)
