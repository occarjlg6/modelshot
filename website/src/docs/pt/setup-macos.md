---
title: Instalar no macOS
description: Instale o Modelshot em um Mac com Apple Silicon ou Intel, com o script ou a partir do pacote.
---

Há um pacote para Apple Silicon e outro para Intel. O script de instalação seleciona o correto.

## Script de instalação

Execute no **Terminal**:

```sh
curl -fsSL {site}/install.sh | sh
```

Depois, abra o **Modelshot** em Aplicativos ou pelo Spotlight. Para usar o comando `modelshot`, abra um novo terminal.

O script grava estes arquivos:

| Caminho | Conteúdo |
| --- | --- |
| `/Applications/Modelshot.app` | Aplicativo para desktop. Fica em `~/Applications` se o seu usuário não puder gravar em `/Applications` |
| `~/.local/lib/modelshot` | Comando, documentação e licenças |
| `~/.local/bin/modelshot` | Link para o comando |
| Perfil do seu shell | Uma linha que adiciona `~/.local/bin` ao `PATH`, só se estiver ausente |

As opções são passadas depois de `sh -s --`:

```sh
# Instalar uma versão específica
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Não modificar o perfil do shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> O aplicativo ainda não é assinado com um Apple Developer ID nem notarizado. O macOS faz essa verificação em arquivos baixados por um navegador, mas não em arquivos baixados por um terminal. Por isso, o aplicativo instalado com o script abre sem avisos, enquanto o macOS pode bloquear o de um pacote baixado no navegador. Execute o script somente a partir do endereço desta página.

## Instalação manual

1. Na [página de versões]({repo}/releases), baixe o pacote para o seu Mac e o arquivo `.sha256` correspondente: `aarch64-apple-darwin.zip` para Apple Silicon ou `x86_64-apple-darwin.zip` para Intel. **Menu Apple → Sobre Este Mac** mostra o processador.
2. Verifique a soma na pasta do download. A saída deve terminar em `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extraia o pacote e arraste o **Modelshot.app** para **Aplicativos**. O arquivo separado `modelshot` é o comando.
4. Se o macOS bloquear o aplicativo, leia a mensagem exata. Consulte o guia da Apple para [abrir um app de um desenvolvedor desconhecido](https://support.apple.com/102445). Se a mensagem informar que o aplicativo está danificado ou contém malware, exclua-o.

## Próximas etapas

- [Início rápido](#your-first-five-minutes)
- [Atualizar](page:setup-update) ou [desinstalar](page:setup-uninstall)
- [Problemas de instalação](page:setup-problems)
