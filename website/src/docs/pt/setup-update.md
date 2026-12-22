---
title: Atualizar o Modelshot
description: Como atualizar o Modelshot, voltar a uma versão anterior e manter seus snapshots.
---

O Modelshot nunca procura atualizações e nunca muda por conta própria. Você decide quando atualizar.

## Atualizar

Execute o comando que você usou para instalar. Ele substitui o programa e mantém seus snapshots, seus benchmarks e suas configurações.

No Linux e no macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

No Windows, depois de fechar o Modelshot:

```powershell
irm {site}/install.ps1 | iex
```

Se o download ou a verificação falhar, a cópia que você tem continua no lugar.

Se você instalou o pacote manualmente, extraia o novo em uma nova pasta e exclua a antiga. Seus dados ficam em outro lugar, por isso nada é perdido. Veja [Pasta de dados](#data-folder).

## Ver qual versão você tem

```sh
modelshot --version
```

No aplicativo, abra **Tools** (ferramentas) e escolha **About Modelshot**. O que mudou em cada versão está na [página de versões]({repo}/releases).

## Voltar a uma versão anterior

No Linux e no macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

No Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Uma versão anterior pode recusar arquivos gravados por uma mais nova. Ela nunca os altera, por isso eles voltam a abrir depois que você atualiza. Por segurança, [faça um backup](#back-up-or-move-your-data) antes de voltar.
