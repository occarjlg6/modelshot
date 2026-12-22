---
title: Build from source
description: Build and install Modelshot with Cargo, for processors and systems without a package.
---

Building Modelshot requires the current stable version of Rust, a C compiler and Git.

## Prerequisites

Install Rust with [rustup](https://rustup.rs/), then the dependencies for your system:

| Operating system | Dependencies |
| --- | --- |
| Debian or Ubuntu | `sudo apt-get install build-essential pkg-config`, and the [desktop app dependencies](page:setup-linux#desktop-app-dependencies) |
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

`cargo fetch` downloads the dependencies. The two `cargo install` commands work offline. Omit the last one to install only the command line.

Cargo installs both programs in `~/.cargo/bin`, or in `%USERPROFILE%\.cargo\bin` on Windows. rustup normally adds that directory to `PATH`.

## Verify the installation

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` creates a simulated example offline and prints the comparison.

## Update or uninstall

To update, run in the repository directory:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

To uninstall the programs and keep your data:

```sh
cargo uninstall modelshot modelshot-desktop
```

If Modelshot is also installed from a package, the shell runs the copy that comes first in `PATH`.
