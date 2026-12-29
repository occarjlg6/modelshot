---
title: Problemas de instalação
description: Mensagens do instalador, erros de compilação e de PATH, avisos do sistema e falhas da interface gráfica, com as soluções.
---

O instalador não altera nada até que todas as verificações sejam concluídas, por isso é seguro executá-lo de novo.

## Mensagens do instalador

### There is no public release yet

Ainda não há pacotes publicados. [Compile a partir do código-fonte](page:setup-from-source).

### GitHub did not answer

O instalador baixa os pacotes de `github.com`. Verifique sua conexão e se um proxy ou firewall a bloqueia. No Linux e no macOS, o instalador usa o proxy definido em `https_proxy`. O PowerShell usa as configurações de proxy do Windows.

### The package differs from its SHA-256

O arquivo baixado não corresponde à soma publicada e, por isso, não foi aberto. Execute o instalador de novo. Se a mensagem se repetir, não instale o pacote. Verifique se um proxy modifica os downloads e [relate o problema]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Inclui as mensagens “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” e “Modelshot needs a 64-bit Windows”. Há pacotes para x86-64 no Linux e no Windows, e para Apple Silicon e Intel no macOS. Para outros processadores, [compile a partir do código-fonte](page:setup-from-source).

### The package needs glibc

Se a mensagem indicar **2.35 or newer**, a versão instalada da glibc é antiga demais. Atualize a distribuição ou [compile a partir do código-fonte](page:setup-from-source). Se indicar que o seu sistema **does not use** glibc, como no Alpine Linux, compile a partir do código-fonte.

### Install the program unzip first

A mensagem informa o programa que falta. O instalador requer `curl` ou `wget`, um dos programas `sha256sum`, `shasum` ou `openssl`, e `unzip` ou `python3`. No Debian e no Ubuntu, execute `sudo apt-get install curl coreutils unzip` e, em seguida, o instalador.

### … is not a version

Informe a versão como aparece na [página de versões]({repo}/releases), por exemplo `0.3.0-alpha.1`.

### … could not be downloaded from the release

Se você pediu uma versão específica, verifique se ela existe na [página de versões]({repo}/releases). Os pacotes de uma nova versão podem levar alguns minutos para aparecer.

### The package does not have the expected files

O pacote está incompleto e nada foi alterado. [Relate o problema]({repo}/issues/new?template=bug_report.yml) e informe a versão.

### The program does not start on this system

O instalador executa a nova versão uma vez antes de alterar qualquer coisa. As linhas acima da mensagem contêm o erro, em geral uma biblioteca do sistema ausente ou desatualizada. Consulte os [requisitos do sistema](page:setup-overview#system-requirements). Se o seu sistema os atender, [relate o problema]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Seu usuário não tem permissão de gravação na pasta ou o disco está cheio. A instalação anterior não foi alterada. Corrija as permissões ou libere espaço e execute o instalador de novo.

### modelshot exists and does not belong to this installer

Em `~/.local/bin` há um arquivo `modelshot` de outra origem, que o instalador não sobrescreve. Mova o arquivo e execute o instalador de novo.

### The installed copy is in use

O Windows não consegue substituir um programa em execução. Feche o Modelshot e os terminais que estiverem executando `modelshot` e execute o instalador de novo.

## Erros de compilação no Windows

### `error calling dlltool 'dlltool.exe': program not found`

O Rust está usando a toolchain GNU, que precisa do `dlltool.exe` do MinGW-w64. Mude para a [toolchain MSVC](page:setup-from-source#windows-toolchain) e compile de novo:

```powershell
rustup default stable-msvc
```

Se `rustc -vV` ainda mostrar um `host` que termina em `windows-gnu`, outra cópia do Rust vem antes no `PATH`. Liste todas as cópias com `where.exe rustc` e desinstale a outra ou remova-a do `PATH`. Se o `rustup` não for encontrado, instale o Rust com o [rustup](https://rustup.rs/).

### `` linker `link.exe` not found ``

Faltam as ferramentas de C++ do Visual Studio. Instale o [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) com a carga de trabalho **Desenvolvimento para desktop com C++**, que inclui o vinculador e o SDK do Windows, e compile de novo.

## Erros ao atualizar ou desinstalar no Windows

### `Access is denied. (os error 5)`

O Windows não permite substituir nem excluir um programa em execução. Com o Modelshot aberto, `cargo install` falha com `failed to move` e `cargo uninstall`, com `failed to remove file`. Feche o Modelshot e os terminais que estiverem executando `modelshot` e execute o comando de novo.

Se o `modelshot` foi desinstalado, mas o `modelshot-desktop` não, desinstale só o aplicativo para desktop:

```powershell
cargo uninstall modelshot-desktop
```

Se o erro persistir, finalize `modelshot-desktop.exe` e `modelshot.exe` na guia **Detalhes** do Gerenciador de Tarefas. O texto antes de `(os error 5)` depende do idioma do Windows.

## Comando não encontrado

Se o terminal mostrar `modelshot: command not found`, `command not found: modelshot` ou que o termo não é reconhecido:

1. Abra um novo terminal. Os que já estavam abertos mantêm o `PATH` antigo.
2. No Linux e no macOS, execute `echo $PATH`. Se `.local/bin` não aparecer, adicione esta linha ao perfil do seu shell, como `~/.zprofile` no macOS ou `~/.bashrc` no Linux:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. No Linux, se a entrada do menu não iniciar o aplicativo, encerre a sessão e entre de novo.

Se o terminal executar uma versão inesperada, há duas cópias instaladas. Para listá-las:

```sh
type -a modelshot
```

No PowerShell, use `Get-Command modelshot -All`.

## Avisos de segurança

Os pacotes ainda não têm uma assinatura verificada, por isso o sistema pode bloquear um pacote baixado no navegador. O [script de instalação](page:setup-overview) não aciona essa verificação, porque só os navegadores marcam os arquivos baixados. Em vez disso, ele verifica a soma SHA-256.

No Mac, a mensagem de que a Apple não pôde verificar se o “Modelshot” está livre de malware significa que a Apple não verificou o aplicativo, e não que encontrou algo. Depois de verificar a soma, você pode [permitir o aplicativo](page:setup-macos#manual-installation) nos ajustes do sistema. No Windows, consulte a [primeira execução](page:setup-windows#manual-installation).

Não desative os recursos de segurança do sistema. Se um aviso informar que o aplicativo está danificado ou que danificará o computador, exclua o pacote.

## O aplicativo para desktop não abre

Inicie-o em um terminal para ver o erro:

```sh
modelshot-desktop
```

```powershell
modelshot-desktop 2>&1 | ForEach-Object { "$_" }
```

- **Linux:** instale as [bibliotecas da interface gráfica](page:setup-linux#desktop-app-dependencies). Erros que mencionam **glutin** ou **winit** indicam o driver de vídeo.
- **Windows:** o aplicativo para desktop requer Direct3D 12. Atualize o driver de vídeo.
- **Sem ambiente gráfico:** use a [linha de comando](#command-line-basics).

As mensagens são explicadas em [O aplicativo não inicia](#the-app-does-not-start).

## Relatar um problema

[Abra uma issue]({repo}/issues/new?template=bug_report.yml) com o sistema operacional, a versão do Modelshot e a mensagem exata. As issues são públicas: não inclua chaves de API, testes salvos nem caminhos pessoais. Para vulnerabilidades, use a [página de segurança]({repo}/security).
