---
title: Modelshot en Windows
description: Cómo instalar Modelshot en Windows desde PowerShell o desde el paquete, sin permisos de administrador.
---

El paquete es para Windows de 64 bits con Direct3D 12. Incluye todo lo que necesita, así que no tienes que instalar Visual C++, WSL ni Rust.

## Instalar con un comando

Abre **PowerShell** desde el menú Inicio y pega esto:

```powershell
irm {site}/install.ps1 | iex
```

Después, abre **Modelshot** desde el menú Inicio. El comando `modelshot` funciona de inmediato en la misma terminal y en las nuevas.

Esto es lo que escribe, todo en tu cuenta de usuario:

| Lugar | Qué es |
| --- | --- |
| `%LOCALAPPDATA%\Programs\Modelshot` | Los programas, las guías y las licencias |
| El menú Inicio | Un acceso directo |
| El `PATH` de tu usuario | La carpeta de los programas |
| **Configuración → Aplicaciones** | Una entrada, para ver la versión y para desinstalar Modelshot |

Para instalar una versión concreta en vez de la última:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

> Los programas todavía no llevan una firma verificada de quien los publica. Windows verifica los archivos que descarga un navegador, y PowerShell no marca sus descargas para esa verificación. Por eso, la aplicación se abre sin preguntas si la instalas con el comando de arriba, y Windows puede mostrar un aviso si descargas el paquete con un navegador. Usa solo la dirección de esta página.

## Instalar a mano

1. Descarga de la [página de versiones]({repo}/releases) el archivo que termina en `x86_64-pc-windows-msvc.zip` y el archivo `.sha256` que está a su lado.
2. Compara los dos valores en PowerShell, en la carpeta de la descarga. Tienen que ser iguales. No importa si las letras son mayúsculas o minúsculas:

   ```powershell
   (Get-FileHash modelshot-*-windows-msvc.zip).Hash
   Get-Content modelshot-*-windows-msvc.zip.sha256
   ```

3. Haz clic con el botón derecho en el ZIP, elige **Extraer todo** y abre `modelshot-desktop.exe` en la carpeta nueva. `modelshot.exe` es el comando, para una terminal.

No inicies los programas dentro del ZIP sin extraerlo.

## Windows en Arm

No hay ningún paquete para procesadores Arm. Windows 11 puede ejecutar en ellos programas para procesadores Intel, y el instalador usa el paquete para Intel. Todavía nadie ha probado Modelshot en esos equipos.

## Siguientes pasos

- [Tus primeros cinco minutos](#your-first-five-minutes)
- [Actualizar](page:setup-update) o [desinstalar](page:setup-uninstall) Modelshot
- [Problemas de instalación](page:setup-problems)
