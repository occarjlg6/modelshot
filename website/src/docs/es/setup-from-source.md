---
title: Compilar desde el código fuente
description: Compila e instala Modelshot con Cargo en procesadores y sistemas sin paquete.
---

Para compilar Modelshot necesitas la versión estable actual de Rust, un compilador de C y Git.

## Requisitos previos

Instala Rust con [rustup](https://rustup.rs/) y después las dependencias de tu sistema:

| Sistema operativo | Dependencias |
| --- | --- |
| Debian o Ubuntu | `sudo apt-get install build-essential pkg-config` y las [dependencias de la interfaz gráfica](page:setup-linux#desktop-app-dependencies) |
| macOS | `xcode-select --install` |
| Windows | Visual Studio C++ Build Tools y un SDK de Windows, con el toolchain MSVC de Rust |

## Compilar e instalar

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` descarga las dependencias. Los dos comandos `cargo install` funcionan sin conexión. Omite el último para instalar solo la línea de comandos.

Cargo instala los dos programas en `~/.cargo/bin`, o en `%USERPROFILE%\.cargo\bin` en Windows. Normalmente, rustup añade esa carpeta al `PATH`.

## Comprobar la instalación

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` crea un ejemplo simulado sin conexión y muestra la comparación.

## Actualizar o desinstalar

Para actualizar, ejecuta en la carpeta del repositorio:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Para desinstalar los programas y conservar los datos:

```sh
cargo uninstall modelshot modelshot-desktop
```

Si Modelshot también está instalado desde un paquete, la shell ejecuta la copia que aparece primero en el `PATH`.
