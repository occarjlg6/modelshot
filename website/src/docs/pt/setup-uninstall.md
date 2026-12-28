---
title: Desinstalar o Modelshot
description: Desinstale o Modelshot e, se quiser, exclua os dados.
---

A desinstalação do Modelshot não exclui os testes, os conjuntos de perguntas nem as configurações.

## Desinstalar os programas

No Linux e no macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

O comando remove os programas, a entrada do menu e a linha adicionada ao perfil do seu shell.

No Windows, abra **Configurações → Aplicativos → Aplicativos instalados**, localize **Modelshot** e selecione **Desinstalar**.

Após uma instalação manual, exclua a pasta extraída. Para uma instalação com o Cargo, consulte [Compilar a partir do código-fonte](page:setup-from-source#update-or-uninstall).

## Excluir os dados

Esta etapa exclui permanentemente todos os testes, conjuntos de perguntas e relatórios da pasta de dados. [Faça backup dos dados](#back-up-or-move-your-data) antes, se ainda puder precisar deles.

1. Localize a pasta de dados: `~/.local/share/modelshot` no Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` no macOS ou `%LOCALAPPDATA%\Modelshot\data` no Windows. Se `MODELSHOT_HOME` estiver definida, os dados estão nessa pasta.
2. Copie os arquivos que quiser manter.
3. Exclua a pasta.

Uma [chave de API](#api-key) lembrada fica no cofre de senhas do sistema, e não nessa pasta. Remova-a no aplicativo antes de desinstalar ou, depois, exclua a entrada **Modelshot** no **Gerenciador de Credenciais** no Windows ou em **Senhas e chaves** no Linux. No macOS, o Modelshot não armazena chaves de API.
