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
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, and the [MSVC toolchain](page:setup-from-source#windows-toolchain) |

### Windows toolchain

Use the MSVC toolchain, the default of rustup on Windows. The GNU toolchain requires MinGW-w64, and Modelshot is not tested with it. Check which one is active:

```powershell
rustc -vV
```

The `host` line must end in `windows-msvc`. If it ends in `windows-gnu`, switch:

```powershell
rustup default stable-msvc
```

`rustup default` applies to all your projects. To switch only in the repository directory, run `rustup override set stable-msvc` there after cloning it.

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

If the build fails on Windows, see [Build errors on Windows](page:setup-problems#build-errors-on-windows).

## Verify the installation

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` creates a simulated example offline and prints the comparison.

## Update or uninstall

On Windows, close Modelshot first. Cargo cannot replace or delete a running program and stops with [`Access is denied. (os error 5)`](page:setup-problems#access-is-denied-os-error-5).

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
