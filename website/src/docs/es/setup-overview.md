---
title: Instalar Modelshot
description: Un comando instala Modelshot en Linux, macOS y Windows, sin permisos de administrador.
---

Modelshot es una aplicación de escritorio y un comando, `modelshot`. Los dos vienen en el mismo paquete y usan los mismos archivos. No necesitas cuenta ni permisos de administrador.

## Instalar con un comando

En Linux y macOS, pega esto en una terminal:

```sh
curl -fsSL {site}/install.sh | sh
```

En Windows, pega esto en PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

Después, abre **Modelshot** desde el menú de tu sistema y elige **Run offline example** (ejecutar el ejemplo sin conexión). Por ahora, la aplicación está en inglés. El ejemplo no necesita clave ni red. Consulta [Tus primeros cinco minutos](#your-first-five-minutes).

Cada sistema tiene su propia página, que explica qué cambia el instalador y cómo instalar a mano: [Linux](page:setup-linux), [macOS](page:setup-macos) y [Windows](page:setup-windows).

## Qué hace el instalador

1. Busca la última versión en GitHub y descarga el paquete para tu sistema.
2. Compara el paquete con su SHA-256. Si no coinciden, se detiene y no abre nada.
3. Inicia una vez el programa nuevo para verificar que funciona en tu ordenador.
4. Pone la aplicación en una carpeta de tu usuario (en un Mac, en Aplicaciones), la añade al menú y deja el comando `modelshot` disponible en las terminales nuevas.

Si falla algún paso, no cambia nada, y la copia que ya tuvieras instalada sigue funcionando. Para [actualizar](page:setup-update), ejecuta otra vez el mismo comando.

Puedes leer el script antes de ejecutarlo: [install.sh]({site}/install.sh) e [install.ps1]({site}/install.ps1).

> El SHA-256 muestra que la descarga está completa y que no se ha alterado desde que se publicó. No demuestra quién la publicó. Los paquetes todavía no llevan una firma verificada de quien los publica.

## Qué necesita tu ordenador

| Sistema | Requisitos |
| --- | --- |
| Linux | Un procesador Intel o AMD de 64 bits (x86-64), glibc 2.35 o posterior, como la de Ubuntu 22.04, y X11 o Wayland con OpenGL para la ventana |
| macOS | Chip de Apple o Intel. Los paquetes se compilan y se prueban en macOS 26 para el chip de Apple y en macOS 15 para Intel |
| Windows | Un Windows de 64 bits con Direct3D 12. El paquete se prueba en Windows Server 2025 |

El programa ocupa unos 50 MB. El comando funciona sin pantalla, por ejemplo en un servidor. Docker solo hace falta para [ejecutar programas en Rust escritos por un modelo](#code-execution).

Para hacer preguntas a un modelo real también necesitas una cuenta con un proveedor o un servidor de modelos en tu ordenador. Consulta [Proveedor](#provider).

## Otras formas de instalar

- **A mano.** Descarga un paquete de la [página de versiones]({repo}/releases), compara su suma de verificación y extráelo. La página de cada sistema explica cómo.
- **Desde el código fuente.** Para otros procesadores y sistemas más antiguos. Consulta [Compilar desde el código fuente](page:setup-from-source).
- **En un ordenador sin internet.** Descarga el paquete en otro ordenador y cópialo en este. A partir de ahí, Modelshot solo necesita la red para preguntar a un proveedor en la nube o para abrir el marketplace.
