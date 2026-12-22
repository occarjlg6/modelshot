---
title: Build from the source code
description: Build and install Modelshot with Rust, for processors and systems that have no package.
---

Build Modelshot yourself if there is no package for your system, or if you want to read the code first. It takes a few minutes and the current stable version of Rust.

## Prepare your system

Install Rust with [rustup](https://rustup.rs/). You also need a C compiler, because the history index uses SQLite.

| System | Install first |
| --- | --- |
| Debian or Ubuntu | `sudo apt-get install build-essential pkg-config`, and the [libraries for the window](page:setup-linux#libraries-for-the-window) |
| macOS | `xcode-select --install` |
| Windows | Visual Studio C++ Build Tools and a Windows SDK, with the MSVC toolchain of Rust |

## Build and install

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` downloads the dependencies, and the two commands after it need no network. Leave out the last one if you only want the command.

Cargo puts both programs in `~/.cargo/bin`, or in `%USERPROFILE%\.cargo\bin` on Windows. That folder has to be in your `PATH`, which rustup normally takes care of.

## Check that it works

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` runs a simulated example without a network and prints how to read it.

## Update and remove

To update, run this in the folder of the source code:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

To remove the programs and keep your data:

```sh
cargo uninstall modelshot modelshot-desktop
```

If you also use the installer of this site, two copies exist. The one that comes first in your `PATH` answers.
