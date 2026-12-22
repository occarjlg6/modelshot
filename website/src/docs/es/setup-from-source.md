---
title: Compilar desde el código fuente
description: Cómo compilar e instalar Modelshot con Rust, para procesadores y sistemas que no tienen paquete.
---

Compila Modelshot por tu cuenta si no hay un paquete para tu sistema o si quieres leer antes el código. Tarda unos minutos y necesitas la versión estable actual de Rust.

## Preparar el sistema

Instala Rust con [rustup](https://rustup.rs/). También necesitas un compilador de C, porque el índice del historial usa SQLite.

| Sistema | Instala antes |
| --- | --- |
| Debian o Ubuntu | `sudo apt-get install build-essential pkg-config`, y las [bibliotecas para la ventana](page:setup-linux#libraries-for-the-window) |
| macOS | `xcode-select --install` |
| Windows | Visual Studio C++ Build Tools y un SDK de Windows, con la cadena de herramientas (toolchain) MSVC de Rust |

## Compilar e instalar

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` descarga las dependencias, y los dos comandos siguientes no necesitan red. Omite el último si solo quieres el comando `modelshot`.

Cargo pone los dos programas en `~/.cargo/bin`, o en `%USERPROFILE%\.cargo\bin` en Windows. Esa carpeta tiene que estar en tu `PATH`, y normalmente rustup se encarga de ello.

## Comprobar que funciona

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` ejecuta un ejemplo simulado sin red y muestra cómo leerlo.

## Actualizar y desinstalar

Para actualizar, ejecuta esto en la carpeta del código fuente:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Para desinstalar los programas y conservar tus datos:

```sh
cargo uninstall modelshot modelshot-desktop
```

Si también usas el instalador de este sitio, tendrás dos copias. Se ejecuta la que aparece primero en tu `PATH`.
