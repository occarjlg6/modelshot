---
title: Problemas de instalação
description: O que cada mensagem do instalador significa e o que fazer quando o Modelshot não abre.
---

Procure a mensagem que você está vendo. O instalador só altera algo depois que todas as verificações dão certo, por isso você sempre pode executá-lo de novo.

## Mensagens do instalador

### There is no public release yet

Ainda não há uma versão pública. Os pacotes não foram publicados. Enquanto isso, você pode [compilar o Modelshot a partir do código-fonte](page:setup-from-source).

### GitHub did not answer

O GitHub não respondeu. O instalador lê os pacotes de `github.com`. Confira sua conexão. Na rede de uma empresa, um proxy ou um filtro pode bloquear o acesso. O instalador para Linux e macOS usa o proxy da variável `https_proxy`. O PowerShell usa o proxy do Windows.

### The package differs from its SHA-256

O pacote não corresponde ao SHA-256 dele. O arquivo mudou no caminho até você, por isso o instalador não o abriu. Execute o comando de novo. Se a mensagem voltar, não instale o pacote. Verifique se sua rede substitui os downloads e [avise-nos]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Não há pacote para este processador. Esta entrada vale para as mensagens “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” e “Modelshot needs a 64-bit Windows”. Existem pacotes para x86-64 no Linux e no Windows, e para Apple Silicon e Intel no macOS. Em outros processadores, [compile o Modelshot a partir do código-fonte](page:setup-from-source).

### The package needs glibc

O pacote precisa da glibc. Esta mensagem tem duas formas. Se ela diz **2.35 or newer**, seu Linux é mais antigo do que aquele em que o pacote foi compilado. Atualize o sistema ou [compile a partir do código-fonte](page:setup-from-source). Se ela diz que o sistema **does not use** glibc, como no Alpine, você precisa compilar o programa.

### Install the program unzip first

Falta instalar um programa, e a mensagem diz qual. O instalador precisa de `curl` ou `wget` para baixar o pacote, de `sha256sum`, `shasum` ou `openssl` para compará-lo e de `unzip` ou `python3` para abri-lo. No Debian e no Ubuntu, execute `sudo apt-get install curl coreutils unzip`. Depois, execute o instalador de novo.

### … is not a version

Isso não é uma versão. Escreva a versão como ela aparece na [página de versões]({repo}/releases), por exemplo `0.3.0`.

### … could not be downloaded from the release

Não foi possível baixar um arquivo da versão. Se você pediu uma versão específica, confira o número dela na [página de versões]({repo}/releases). Uma versão nova também pode precisar de alguns minutos até que o pacote para o seu sistema esteja lá.

### The package does not have the expected files

O pacote não tem os arquivos esperados, então o instalador não alterou nada. [Diga para nós]({repo}/issues/new?template=bug_report.yml) qual era a versão.

### The program does not start on this system

O programa não inicia neste sistema. O instalador inicia o novo programa uma vez antes de alterar qualquer coisa. Desta vez ele não iniciou, e as linhas acima da mensagem dizem por quê. Em geral, uma biblioteca do sistema está faltando ou é antiga demais. Compare seu sistema com [o que o Modelshot exige](page:setup-overview#what-your-computer-needs) e [avise-nos]({repo}/issues/new?template=bug_report.yml) se ele deveria funcionar.

### The folder … could not be written

Não foi possível gravar em uma pasta. Seu usuário não pode gravar na pasta que a mensagem indica, ou o disco está cheio. A cópia que estava instalada antes continua no lugar. Recupere a permissão para gravar na pasta ou libere espaço e execute o instalador de novo.

### modelshot exists and does not belong to this installer

Já existe um `modelshot` que não pertence a este instalador. Alguma outra coisa o colocou em `~/.local/bin`. O instalador não substitui o que não foi gravado por ele. Mova esse arquivo para outro lugar e execute o instalador de novo.

### The installed copy is in use

A cópia instalada está em uso. O Windows não consegue substituir um programa em execução. Feche o Modelshot e todos os terminais que estão executando `modelshot` e, depois, execute o instalador de novo.

## O comando não é encontrado

Se o terminal disser `modelshot: command not found`, `command not found: modelshot`, `modelshot: comando não encontrado` ou que o termo não é reconhecido:

1. Abra um novo terminal. Um terminal que já estava aberto mantém o `PATH` antigo.
2. No Linux e no macOS, veja seu `PATH` com `echo $PATH`. Se `.local/bin` não estiver nele, adicione esta linha ao perfil do seu shell, como `~/.zprofile` ou `~/.profile`:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. No Linux, saia da sessão e entre de novo se o item do menu não iniciar o aplicativo.

Se a versão errada responder, você tem duas cópias. Isto mostra onde elas estão:

```sh
type -a modelshot
```

No PowerShell, use `Get-Command modelshot -All`.

## O sistema mostra um aviso

Os pacotes ainda não têm uma assinatura verificada de quem os publica, por isso seu sistema pode bloquear um pacote que você baixou com um navegador. O [instalador](page:setup-overview) evita a pergunta, porque a marca que inicia essa verificação vem do navegador. Em vez disso, ele compara o SHA-256.

Nunca desative a proteção do seu sistema. Se um aviso disser que o aplicativo está danificado ou contém malware, exclua o pacote.

## A janela não abre

Inicie o aplicativo em um terminal para ler o motivo:

```sh
modelshot-desktop
```

- **No Linux**, instale as [bibliotecas para a janela](page:setup-linux#libraries-for-the-window). Um erro com **glutin** ou **winit** aponta para o driver de vídeo.
- **No Windows**, a janela precisa do Direct3D 12. Atualize o driver de vídeo.
- **Sem uma tela**, por exemplo em um servidor, use o [comando](#command-line-basics).

O manual explica todas as mensagens: [O aplicativo não inicia](#the-app-does-not-start).

## Se o problema continuar

[Envie um relato]({repo}/issues/new?template=bug_report.yml) com seu sistema, a versão do Modelshot e a mensagem exata. Não inclua chaves de API, snapshots nem caminhos de pastas pessoais, porque os relatos são públicos. Para um problema de segurança, use a [página de segurança]({repo}/security) em vez de enviar um relato.
