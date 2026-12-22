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
| Windows | Visual Studio C++ Build Tools e um SDK do Windows, com a toolchain MSVC do Rust |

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

## Verificar a instalação

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` cria um exemplo simulado offline e mostra a comparação.

## Atualizar ou desinstalar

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
