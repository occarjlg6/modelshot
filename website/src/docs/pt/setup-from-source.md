---
title: Compilar a partir do código-fonte
description: Compile e instale o Modelshot com o Rust, para processadores e sistemas para os quais não há pacote.
---

Compile o Modelshot por conta própria se não houver um pacote para o seu sistema ou se você quiser ler o código antes. Isso leva alguns minutos e exige a versão estável atual do Rust.

## Preparar o sistema

Instale o Rust com o [rustup](https://rustup.rs/). Você também precisa de um compilador C, porque o índice do histórico usa o SQLite.

| Sistema | Instale primeiro |
| --- | --- |
| Debian ou Ubuntu | `sudo apt-get install build-essential pkg-config` e as [bibliotecas para a janela](page:setup-linux#libraries-for-the-window) |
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

`cargo fetch` baixa as dependências, e os dois comandos seguintes não precisam de rede. Deixe o último de fora se você só quiser o comando `modelshot`.

O Cargo coloca os dois programas em `~/.cargo/bin`, ou em `%USERPROFILE%\.cargo\bin` no Windows. Essa pasta precisa estar no seu `PATH`, e normalmente o rustup cuida disso.

## Verificar se funciona

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` executa um exemplo simulado sem rede e mostra no terminal como lê-lo.

## Atualizar e remover

Para atualizar, execute isto na pasta do código-fonte:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Para remover os programas e manter seus dados:

```sh
cargo uninstall modelshot modelshot-desktop
```

Se você também usa o instalador deste site, existem duas cópias. A que vem primeiro no seu `PATH` é a que responde.
