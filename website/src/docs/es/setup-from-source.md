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
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con la carga de trabajo **Desarrollo para el escritorio con C++** y el [toolchain MSVC](page:setup-from-source#windows-toolchain) |

### Toolchain en Windows

Usa el toolchain MSVC, el predeterminado de rustup en Windows. El toolchain GNU necesita MinGW-w64, y Modelshot no se prueba con él. Comprueba cuál está activo:

```powershell
rustc -vV
```

La línea `host` debe terminar en `windows-msvc`. Si termina en `windows-gnu`, cambia de toolchain:

```powershell
rustup default stable-msvc
```

`rustup default` se aplica a todos tus proyectos. Para cambiar de toolchain solo en la carpeta del repositorio, ejecuta en ella `rustup override set stable-msvc` después de clonarlo.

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

Si la compilación falla en Windows, consulta [Errores de compilación en Windows](page:setup-problems#build-errors-on-windows).

## Comprobar la instalación

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` crea un ejemplo simulado sin conexión y muestra la comparación.

## Actualizar o desinstalar

En Windows, cierra antes Modelshot. Cargo no puede sustituir ni eliminar un programa en ejecución y se detiene con [`Access is denied. (os error 5)`](page:setup-problems#access-is-denied-os-error-5).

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
