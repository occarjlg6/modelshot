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
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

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
4. Abre **Modelshot**. La primera vez, macOS bloquea las aplicaciones descargadas con el navegador que no están notarizadas, como esta. El aviso dice que «Modelshot» no se ha abierto y que Apple no ha podido verificar que no contenga software malicioso.

   Eso significa que Apple no ha revisado la aplicación, no que haya encontrado software malicioso. El texto exacto depende de la versión de macOS. Si la suma coincide:

   1. Cierra el aviso sin elegir el botón que mueve la aplicación a la papelera.
   2. Abre **Ajustes del Sistema → Privacidad y seguridad** y baja hasta **Seguridad**.
   3. Elige **Abrir igualmente** y confirma. El botón está disponible durante aproximadamente una hora después del bloqueo.

   Consulta la guía de Apple para [abrir apps de forma segura](https://support.apple.com/102445).

> Si macOS indica que la aplicación **está dañada** o que **dañará el ordenador**, no la abras. Elimina la aplicación y el paquete.

## Siguientes pasos

- [Inicio rápido](#quickstart)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall)
- [Problemas de instalación](page:setup-problems)
