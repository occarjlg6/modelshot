---
title: Remover o Modelshot
description: Remova o programa e só exclua seus snapshots se quiser.
---

Remover o programa nunca exclui seus snapshots, seus benchmarks nem suas configurações. Essa é uma etapa separada.

## Remover o programa

No Linux e no macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Este comando remove os programas, o item do menu e a linha que o instalador adicionou ao perfil do seu shell.

No Windows, abra **Configurações → Aplicativos → Aplicativos instalados**, procure **Modelshot** e escolha **Desinstalar**.

Se você extraiu o pacote manualmente, exclua a pasta dele. Se você compilou o programa com o Cargo, veja [Compilar a partir do código-fonte](page:setup-from-source#update-and-remove).

## Excluir seus dados

Isto exclui todos os snapshots, benchmarks e relatórios da pasta de dados, e nada pode trazê-los de volta. Se você não tiver certeza, [faça um backup](#back-up-or-move-your-data) antes.

1. Encontre a pasta. Ela é `~/.local/share/modelshot` no Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` no macOS e `%LOCALAPPDATA%\Modelshot\data` no Windows. Se você definiu `MODELSHOT_HOME`, é a pasta que você escolheu.
2. Veja se há nela algo que você queira guardar.
3. Exclua-a como você exclui qualquer outra pasta.

Se você marcou a caixa para lembrar uma [chave de API](#api-key), a chave está no cofre de senhas do seu sistema e não nesta pasta. Remova-a no aplicativo antes de desinstalar. Você também pode excluí-la depois. Procure **Modelshot** no **Gerenciador de Credenciais** do Windows ou em **Senhas e chaves** no Linux. No macOS, o Modelshot nunca guarda a chave.
