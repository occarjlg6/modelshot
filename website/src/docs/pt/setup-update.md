---
title: Atualizar o Modelshot
description: Atualize o Modelshot, consulte a versão instalada ou instale uma versão anterior.
---

O Modelshot não procura nem instala atualizações automaticamente.

## Atualizar

Execute o script de instalação de novo. Ele substitui os programas e mantém os testes, os conjuntos de perguntas e as configurações. No Windows, feche o Modelshot antes de continuar.

```sh
curl -fsSL {site}/install.sh | sh
```

```powershell
irm {site}/install.ps1 | iex
```

Se o download ou a verificação falhar, a versão instalada não é alterada.

Após uma instalação manual, extraia o novo pacote em outra pasta e exclua a antiga. Os dados ficam armazenados em outro local. Consulte [Pasta de dados](#data-folder).

## Consultar a versão instalada

```sh
modelshot --version
```

No aplicativo, abra **Menu → Configurações** e selecione **Mostrar a versão**. As novidades de cada versão estão na [página de versões]({repo}/releases).

## Instalar uma versão anterior

Indique a versão ao executar o script de instalação:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1
```

```powershell
$env:MODELSHOT_VERSION = '0.3.0-alpha.1'
irm {site}/install.ps1 | iex
```

Uma versão anterior pode não abrir arquivos gravados por uma versão mais recente. Ela não modifica esses arquivos. [Faça backup dos dados](#back-up-or-move-your-data) antes de instalar uma versão anterior.
