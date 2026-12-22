---
title: Compilar a partir do código-fonte
description: Compile e instale o Modelshot com o Cargo em processadores e sistemas sem pacote.
---

A compilação do Modelshot requer a versão estável atual do Rust, um compilador C e o Git.

## Pré-requisitos

Instale o Rust com o [rustup](https://rustup.rs/) e, em seguida, as dependências do seu sistema:

| Sistema operacional | Dependências |
| --- | --- |
| Debian ou Ubuntu | `sudo apt-get install build-essential pkg-config` e as [bibliotecas da interface gráfica](page:setup-linux#desktop-app-dependencies) |
| macOS | `xcode-select --install` |
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) com a carga de trabalho **Desenvolvimento para desktop com C++** e a [toolchain MSVC](page:setup-from-source#windows-toolchain) |

### Toolchain no Windows

Use a toolchain MSVC, a padrão do rustup no Windows. A toolchain GNU requer o MinGW-w64, e o Modelshot não é testado com ela. Verifique qual está ativa:

```powershell
rustc -vV
```

A linha `host` deve terminar em `windows-msvc`. Se terminar em `windows-gnu`, troque a toolchain:

```powershell
rustup default stable-msvc
```

`rustup default` vale para todos os seus projetos. Para trocar somente na pasta do repositório, execute nela `rustup override set stable-msvc` depois de cloná-lo.

## Compilar e instalar

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` baixa as dependências. Os dois comandos `cargo install` funcionam offline. Omita o último para instalar apenas a linha de comando.

O Cargo instala os dois programas em `~/.cargo/bin` ou, no Windows, em `%USERPROFILE%\.cargo\bin`. Normalmente, o rustup adiciona essa pasta ao `PATH`.

Se a compilação falhar no Windows, consulte [Erros de compilação no Windows](page:setup-problems#build-errors-on-windows).

## Verificar a instalação

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` cria um exemplo simulado offline e mostra a comparação.

## Atualizar ou desinstalar

No Windows, feche o Modelshot antes de continuar. O Cargo não consegue substituir nem excluir um programa em execução e falha com [`Access is denied. (os error 5)`](page:setup-problems#access-is-denied-os-error-5).

Para atualizar, execute na pasta do repositório:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Para desinstalar os programas e manter os dados:

```sh
cargo uninstall modelshot modelshot-desktop
```

Se o Modelshot também estiver instalado a partir de um pacote, o shell executa a cópia que aparece primeiro no `PATH`.
