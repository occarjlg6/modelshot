---
title: Instalar Modelshot
description: Instala la aplicación de escritorio y la línea de comandos de Modelshot en Linux, macOS y Windows.
---

El paquete contiene la aplicación de escritorio y el comando `modelshot`, que usan los mismos archivos. La instalación no requiere cuenta ni permisos de administrador.

## Script de instalación

En Linux y macOS, ejecuta en una terminal:

```sh
curl -fsSL {site}/install.sh | sh
```

En Windows, ejecuta en PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

La aplicación se inicia en inglés. Para [cambiar el idioma](#language), abre **Settings**.

Para comprobar la instalación, abre **Modelshot** y selecciona **Herramientas → Ejecutar ejemplo sin conexión**. Se abre una comparación simulada que no necesita clave de API ni acceso a la red. Para crear tus propias instantáneas, sigue el [Inicio rápido](#quickstart).

Los archivos instalados, las opciones y la instalación manual se describen en las páginas de [Linux](page:setup-linux), [macOS](page:setup-macos) y [Windows](page:setup-windows).

## Pasos de la instalación

1. El script busca la última versión en GitHub y descarga el paquete para tu sistema.
2. Compara la suma SHA-256 del paquete con el valor publicado. Si no coinciden, la instalación se detiene.
3. Ejecuta una vez la versión nueva para comprobar que arranca.
4. Instala la aplicación para el usuario actual, añade una entrada al menú y deja disponible el comando `modelshot` en las terminales nuevas. En macOS, la aplicación se instala en Aplicaciones.

Si falla algún paso, la instalación existente no se modifica. Para [actualizar](page:setup-update), ejecuta otra vez el mismo comando.

El código de los dos scripts es público: [install.sh]({site}/install.sh) e [install.ps1]({site}/install.ps1).

> La suma de verificación confirma que la descarga coincide con el archivo publicado. No identifica a quien lo publica. Los paquetes todavía no llevan una firma verificada.

## Requisitos del sistema

Modelshot ocupa unos 50 MB en disco. La línea de comandos también funciona en servidores sin escritorio gráfico.

| Sistema operativo | Requisitos |
| --- | --- |
| Linux | Procesador Intel o AMD de 64 bits (x86-64) y glibc 2.35 o posterior. La aplicación de escritorio requiere además X11 o Wayland con OpenGL |
| macOS | Procesador Apple Silicon o Intel |
| Windows | Windows de 64 bits en un procesador Intel o AMD. La aplicación de escritorio requiere además Direct3D 12 |

### Configuraciones probadas

Los paquetes se compilan y se prueban en Ubuntu 22.04, macOS 26 (Apple Silicon), macOS 15 (Intel) y Windows Server 2025.

### Dependencias opcionales

- **Docker**, para [ejecutar código en Rust generado por un modelo](#code-execution).
- **Una clave de API o un servidor de modelos local**, para probar un modelo real. Consulta [Proveedor](#provider).

El ejemplo sin conexión no necesita ninguna de las dos cosas.

## Otros métodos de instalación

- **Instalación manual.** Descarga un paquete de la [página de versiones]({repo}/releases), verifica su suma y extráelo. La página de cada sistema indica los pasos.
- **Compilación desde el código fuente.** Para otros procesadores y sistemas más antiguos. Consulta [Compilar desde el código fuente](page:setup-from-source).
- **Instalación sin conexión.** Descarga el paquete en otro ordenador y cópialo. Una vez instalado, solo necesitan conexión los proveedores en la nube y el marketplace.
