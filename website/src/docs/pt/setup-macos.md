---
title: Modelshot no macOS
description: Instale o Modelshot em um Mac com Apple Silicon ou Intel, com um comando ou com o pacote.
---

Há um pacote para Apple Silicon e outro para Intel. O instalador escolhe o certo.

## Instalar com um comando

Abra o **Terminal** e cole isto:

```sh
curl -fsSL {site}/install.sh | sh
```

Depois, abra o **Modelshot** na pasta Aplicativos ou com o Spotlight. Abra um novo terminal para usar o comando `modelshot`.

O que o instalador grava:

| Local | O que é |
| --- | --- |
| `/Applications/Modelshot.app` | O aplicativo. Ele vai para `~/Applications` se o seu usuário não puder gravar na primeira pasta |
| `~/.local/lib/modelshot` | O comando, os guias e as licenças |
| `~/.local/bin/modelshot` | Um link para o comando |
| O perfil do seu shell | Uma linha que adiciona `~/.local/bin` ao `PATH`, só se essa pasta ainda não estiver nele |

Adicione opções depois de `sh -s --`:

```sh
# Uma versão específica em vez da mais recente
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Não alterar o perfil do shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> O aplicativo ainda não tem a assinatura de um Apple Developer ID nem foi autenticado pela Apple (notarização). O macOS verifica isso nos arquivos que um navegador baixa, e um terminal não marca para essa verificação os arquivos que ele baixa. Por isso, o aplicativo abre sem perguntas quando você o instala com o comando acima, e o macOS pode bloqueá-lo quando você baixa o pacote com um navegador. Use apenas o endereço que está nesta página.

## Instalar manualmente

1. Abra **menu Apple → Sobre Este Mac**. Para um chip da série M, escolha o arquivo que termina em `aarch64-apple-darwin.zip`. Para um processador Intel, escolha `x86_64-apple-darwin.zip`. Os dois estão na [página de versões]({repo}/releases). Baixe também o arquivo `.sha256` que está ao lado do arquivo escolhido.
2. Compare o pacote com esse arquivo, na pasta do download. A resposta precisa terminar em `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extraia o pacote e arraste **Modelshot.app** para **Aplicativos**. O arquivo separado `modelshot` é o comando.
4. Se o macOS não deixar você abrir o aplicativo, leia a mensagem exata. A Apple explica [como abrir um app de um desenvolvedor desconhecido](https://support.apple.com/102445). Se um aviso disser que o aplicativo está danificado ou contém malware, exclua-o.

## Próximos passos

- [Seus primeiros cinco minutos](#your-first-five-minutes)
- [Atualizar](page:setup-update) ou [remover](page:setup-uninstall) o Modelshot
- [Problemas de instalação](page:setup-problems)
