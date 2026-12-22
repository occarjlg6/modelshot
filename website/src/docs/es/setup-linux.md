---
title: Modelshot en Linux
description: Cómo instalar Modelshot en Linux con un comando o desde el paquete, y qué bibliotecas necesita su ventana.
---

El paquete es para procesadores Intel y AMD de 64 bits (x86-64) con glibc 2.35 o posterior. La incluyen Ubuntu 22.04, Debian 12, Fedora 36 y todas las versiones posteriores.

## Instalar con un comando

```sh
curl -fsSL {site}/install.sh | sh
```

El instalador necesita `curl` o `wget`, y `unzip` o `python3` para abrir el paquete. Cuando termine, abre una terminal nueva para usar el comando `modelshot`.

Esto es lo que escribe, todo dentro de tu carpeta personal:

| Lugar | Qué es |
| --- | --- |
| `~/.local/lib/modelshot` | Los programas, las guías y las licencias |
| `~/.local/bin/modelshot` y `modelshot-desktop` | Enlaces a los dos programas |
| `~/.local/share/applications` | La entrada del menú |
| `~/.local/share/icons` | El icono |
| El perfil de tu shell | Una línea que añade `~/.local/bin` al `PATH`, solo si faltaba |

Añade las opciones después de `sh -s --`:

```sh
# Una versión concreta en vez de la última
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Sin tocar el perfil de tu shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Bibliotecas para la ventana

La mayoría de los escritorios ya las tienen. El instalador te avisa si falta alguna. En Debian y Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

En otras distribuciones, busca los paquetes que contienen `libxkbcommon-x11.so.0`, `libEGL.so.1` y `libGL.so.1`. El comando `modelshot` no necesita ninguna.

## Instalar a mano

1. Descarga de la [página de versiones]({repo}/releases) el archivo que termina en `x86_64-unknown-linux-gnu.zip` y el archivo `.sha256` que está a su lado.
2. Compara los dos en la carpeta de la descarga. La respuesta tiene que terminar en `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extrae el paquete e inicia la aplicación:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Los programas funcionan desde cualquier carpeta. Si la terminal responde `Permission denied` (permiso denegado), ejecuta antes `chmod u+x modelshot modelshot-desktop`.

## Subsistema de Windows para Linux

Usa el mismo comando dentro de la distribución de Linux. La ventana necesita WSLg, que viene con Windows 11 y con las versiones actuales de WSL. En una de las primeras versiones preliminares, la ventana se cerraba al cambiarla de tamaño con WSLg. Todavía nadie ha probado si sigue ocurriendo. Si te pasa, usa en su lugar el [paquete para Windows](page:setup-windows).

## Siguientes pasos

- [Tus primeros cinco minutos](#your-first-five-minutes)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall) Modelshot
- [Problemas de instalación](page:setup-problems)
