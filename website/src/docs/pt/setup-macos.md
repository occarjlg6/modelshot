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
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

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
4. Abra o **Modelshot**. Na primeira vez, o macOS bloqueia aplicativos baixados no navegador que não são notarizados, como este. A mensagem informa que o “Modelshot” não foi aberto e que a Apple não pôde verificar se ele está livre de malware.

   Isso significa que a Apple não verificou o aplicativo, e não que encontrou malware. O texto exato depende da versão do macOS. Se a soma estiver correta:

   1. Feche a mensagem sem escolher o botão que move o aplicativo para o Lixo.
   2. Abra **Ajustes do Sistema → Privacidade e Segurança** e role até **Segurança**.
   3. Escolha **Abrir Mesmo Assim** e confirme. O botão fica disponível por cerca de uma hora após o bloqueio.

   Consulte o guia da Apple para [abrir apps com segurança](https://support.apple.com/102445).

> Se o macOS informar que o aplicativo **está danificado** ou que **danificará o computador**, não o abra. Exclua o aplicativo e o pacote.

## Próximas etapas

- [Início rápido](#quickstart)
- [Atualizar](page:setup-update) ou [desinstalar](page:setup-uninstall)
- [Problemas de instalação](page:setup-problems)
