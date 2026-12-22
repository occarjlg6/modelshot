---
title: Modelshot en macOS
description: Cómo instalar Modelshot en un Mac con chip de Apple o Intel, con un comando o desde el paquete.
---

Hay un paquete para el chip de Apple y otro para Intel. El instalador elige el que corresponde.

## Instalar con un comando

Abre **Terminal** y pega esto:

```sh
curl -fsSL {site}/install.sh | sh
```

Después, abre **Modelshot** desde Aplicaciones o con Spotlight. Abre una terminal nueva para usar el comando `modelshot`.

Esto es lo que escribe:

| Lugar | Qué es |
| --- | --- |
| `/Applications/Modelshot.app` | La aplicación. Va a `~/Applications` si tu usuario no puede escribir en la primera carpeta |
| `~/.local/lib/modelshot` | El comando, las guías y las licencias |
| `~/.local/bin/modelshot` | Un enlace al comando |
| El perfil de tu shell | Una línea que añade `~/.local/bin` al `PATH`, solo si faltaba |

Añade las opciones después de `sh -s --`:

```sh
# Una versión concreta en vez de la última
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Sin tocar el perfil de tu shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> La aplicación todavía no está firmada con un ID de desarrollador de Apple ni certificada ante notario por Apple. macOS lo verifica en los archivos que descarga un navegador, y una terminal no marca sus descargas para esa verificación. Por eso, la aplicación se abre sin preguntas si la instalas con el comando de arriba, y macOS puede bloquearla si descargas el paquete con un navegador. Usa solo la dirección de esta página.

## Instalar a mano

1. Abre **menú Apple → Acerca de este Mac**. Para un chip de la serie M, elige el archivo que termina en `aarch64-apple-darwin.zip`. Para un procesador Intel, elige `x86_64-apple-darwin.zip`. Los dos están en la [página de versiones]({repo}/releases). Descarga también el archivo `.sha256` que está a su lado.
2. Compara el paquete con ese archivo, en la carpeta de la descarga. La respuesta tiene que terminar en `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extrae el paquete y arrastra **Modelshot.app** a **Aplicaciones**. El archivo `modelshot`, que va aparte, es el comando.
4. Si macOS no te deja abrir la aplicación, lee el mensaje exacto. Apple explica [cómo abrir una app de un desarrollador desconocido](https://support.apple.com/102445). Si un aviso dice que la aplicación está dañada o contiene software malicioso, elimínala.

## Siguientes pasos

- [Tus primeros cinco minutos](#your-first-five-minutes)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall) Modelshot
- [Problemas de instalación](page:setup-problems)
