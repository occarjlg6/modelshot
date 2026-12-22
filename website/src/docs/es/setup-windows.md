---
title: Instalar en Windows
description: Instala Modelshot en Windows desde PowerShell o desde el paquete, sin permisos de administrador.
---

El paquete es compatible con Windows de 64 bits. La aplicación de escritorio requiere Direct3D 12. No se necesitan Visual C++, WSL ni Rust.

## Script de instalación

Ejecuta en **PowerShell**:

```powershell
irm {site}/install.ps1 | iex
```

Después, abre **Modelshot** desde el menú Inicio. El comando `modelshot` está disponible en la terminal actual y en las nuevas.

El script hace estos cambios, todos para el usuario actual:

| Ubicación | Contenido |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Programas, documentación y licencias |
| Menú Inicio | Un acceso directo |
| `PATH` del usuario | La carpeta de los programas |
| **Configuración → Aplicaciones** | Una entrada que muestra la versión y permite desinstalar Modelshot |

Para instalar una versión concreta:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> Los programas todavía no llevan una firma verificada. Windows comprueba los archivos descargados desde un navegador, pero no los que descarga PowerShell. Por eso, la aplicación instalada con el script se abre sin avisos, mientras que Windows puede mostrar uno con un paquete descargado con el navegador. Ejecuta el script únicamente desde la dirección de esta página.

## Instalación manual

1. Descarga de la [página de versiones]({repo}/releases) el archivo que termina en `x86_64-pc-windows-msvc.zip` y su archivo `.sha256`.
2. Compara los dos valores en PowerShell, en la carpeta de descarga. Deben ser iguales, sin distinguir mayúsculas de minúsculas:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Haz clic con el botón derecho en el archivo ZIP, selecciona **Extraer todo** y abre `modelshot-desktop.exe` en la carpeta nueva. `modelshot.exe` es el programa de línea de comandos.

Extrae el archivo ZIP antes de ejecutar los programas.

## Windows en Arm

No hay paquete para Arm. El script instala el paquete para Intel, que Windows 11 ejecuta mediante emulación. Esta configuración no se ha probado.

## Siguientes pasos

- [Inicio rápido](#your-first-five-minutes)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall)
- [Problemas de instalación](page:setup-problems)
