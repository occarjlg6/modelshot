---
title: Instalar en Linux
description: Instala Modelshot en Linux con el script o desde el paquete, y las dependencias de la interfaz gráfica.
---

El paquete es compatible con procesadores Intel y AMD de 64 bits (x86-64) y glibc 2.35 o posterior, que incluyen Ubuntu 22.04, Debian 12, Fedora 36 y versiones posteriores.

## Script de instalación

```sh
curl -fsSL {site}/install.sh | sh
```

El script requiere `curl` o `wget`, y `unzip` o `python3`. Al terminar, abre una terminal nueva para usar el comando `modelshot`.

Escribe estos archivos, todos en tu carpeta personal:

| Ruta | Contenido |
| --- | --- |
| `~/.local/lib/modelshot` | Programas, documentación y licencias |
| `~/.local/bin/modelshot` y `modelshot-desktop` | Enlaces a los dos programas |
| `~/.local/share/applications` | Entrada del menú |
| `~/.local/share/icons` | Icono |
| Perfil de tu shell | Una línea que añade `~/.local/bin` al `PATH`, solo si falta. Con Bash, la línea se añade también a un perfil de inicio de sesión que no carga `~/.bashrc` |

Las opciones se pasan después de `sh -s --`:

```sh
# Instalar una versión concreta
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# No modificar el perfil de la shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Dependencias de la interfaz gráfica

La mayoría de los escritorios ya incluyen estas bibliotecas. El script indica las que faltan. En Debian y Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

En otras distribuciones, instala los paquetes que contienen `libxkbcommon-x11.so.0`, `libEGL.so.1` y `libGL.so.1`. El comando `modelshot` no necesita ninguna.

## Instalación manual

1. Descarga de la [página de versiones]({repo}/releases) el archivo que termina en `x86_64-unknown-linux-gnu.zip` y su archivo `.sha256`.
2. Verifica la suma en la carpeta de descarga. La salida debe terminar en `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extrae el paquete e inicia la aplicación:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Los programas funcionan desde cualquier carpeta. Si la shell muestra `Permission denied`, ejecuta antes `chmod u+x modelshot modelshot-desktop`.

## Windows Subsystem for Linux

Ejecuta el script de instalación dentro de la distribución de Linux. La aplicación de escritorio requiere WSLg, incluido en Windows 11 y en las versiones actuales de WSL.

En una versión preliminar, la aplicación se cerraba al cambiar el tamaño de la ventana con WSLg. No se ha vuelto a probar. Si ocurre, usa el [paquete para Windows](page:setup-windows).

## Siguientes pasos

- [Inicio rápido](#quickstart)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall)
- [Problemas de instalación](page:setup-problems)
