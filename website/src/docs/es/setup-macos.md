---
title: Instalar en macOS
description: Instala Modelshot en un Mac con Apple Silicon o Intel, con el script o desde el paquete.
---

Hay un paquete para Apple Silicon y otro para Intel. El script de instalación selecciona el adecuado.

## Script de instalación

Ejecuta en **Terminal**:

```sh
curl -fsSL {site}/install.sh | sh
```

Después, abre **Modelshot** desde Aplicaciones o Spotlight. Para usar el comando `modelshot`, abre una terminal nueva.

El script escribe estos archivos:

| Ruta | Contenido |
| --- | --- |
| `/Applications/Modelshot.app` | Aplicación de escritorio. Se instala en `~/Applications` si tu usuario no puede escribir en `/Applications` |
| `~/.local/lib/modelshot` | Comando, documentación y licencias |
| `~/.local/bin/modelshot` | Enlace al comando |
| Perfil de tu shell | Una línea que añade `~/.local/bin` al `PATH`, solo si falta |

Las opciones se pasan después de `sh -s --`:

```sh
# Instalar una versión concreta
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# No modificar el perfil de la shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

> La aplicación todavía no está firmada con un Apple Developer ID ni notarizada. macOS hace esa comprobación con los archivos descargados desde un navegador, pero no con los descargados desde una terminal. Por eso, la aplicación instalada con el script se abre sin avisos, mientras que macOS puede bloquear la de un paquete descargado con el navegador. Ejecuta el script únicamente desde la dirección de esta página.

## Instalación manual

1. Descarga de la [página de versiones]({repo}/releases) el paquete para tu Mac y su archivo `.sha256`: `aarch64-apple-darwin.zip` para Apple Silicon o `x86_64-apple-darwin.zip` para Intel. Puedes ver el procesador en **menú Apple → Acerca de este Mac**.
2. Verifica la suma en la carpeta de descarga. La salida debe terminar en `OK`:

   ```sh
   shasum -a 256 -c modelshot-*-apple-darwin.zip.sha256
   ```

3. Extrae el paquete y arrastra **Modelshot.app** a **Aplicaciones**. El archivo `modelshot`, aparte, es el comando.
4. Si macOS bloquea la aplicación, lee el mensaje exacto. Consulta la guía de Apple para [abrir una app de un desarrollador desconocido](https://support.apple.com/102445). Si el mensaje indica que la aplicación está dañada o contiene software malicioso, elimínala.

## Siguientes pasos

- [Inicio rápido](#your-first-five-minutes)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall)
- [Problemas de instalación](page:setup-problems)
